use crate::engines::image_engine::ImageEngine;
use crate::models::{
    ConversionPreset, PdfFitMode, PdfPageOrientation, PdfPageSizeMode,
};
use crate::settings::SettingsStore;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, RgbaImage};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use std::ffi::{c_char, c_double, c_int, c_void, CString};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MM_TO_PT: f32 = 72.0 / 25.4;
static PDFIUM_LOCK: Mutex<()> = Mutex::new(());

pub struct PdfEngine;

impl PdfEngine {
    /// Converts Images or Text/Markdown to PDF, OR resizes & compresses an existing PDF.
    pub fn convert_to_pdf(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        let ext = input_path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "pdf" => Self::resize_and_compress_pdf(input_path, output_path, preset, on_progress),
            "txt" | "md" | "markdown" | "log" | "csv" | "json" | "xml" => {
                Self::text_to_pdf(input_path, output_path, preset, on_progress)
            }
            _ => Self::image_to_pdf(input_path, output_path, preset, on_progress),
        }
    }

    /// Computes target page dimensions in PDF points (1/72 inch).
    pub fn resolve_target_points(
        orig_w: f32,
        orig_h: f32,
        preset: &ConversionPreset,
    ) -> (f32, f32) {
        let (mut w, mut h) = match preset.pdf_page_size_mode {
            PdfPageSizeMode::Original => (orig_w, orig_h),
            PdfPageSizeMode::A4 => (210.0 * MM_TO_PT, 297.0 * MM_TO_PT),
            PdfPageSizeMode::A5 => (148.0 * MM_TO_PT, 210.0 * MM_TO_PT),
            PdfPageSizeMode::A3 => (297.0 * MM_TO_PT, 420.0 * MM_TO_PT),
            PdfPageSizeMode::Letter => (215.9 * MM_TO_PT, 279.4 * MM_TO_PT),
            PdfPageSizeMode::Legal => (215.9 * MM_TO_PT, 355.6 * MM_TO_PT),
            PdfPageSizeMode::CustomMm => (
                preset.pdf_custom_width_mm.max(20.0) * MM_TO_PT,
                preset.pdf_custom_height_mm.max(20.0) * MM_TO_PT,
            ),
            PdfPageSizeMode::ScalePercent => {
                let s = (preset.pdf_scale_percent.clamp(10.0, 400.0)) / 100.0;
                (orig_w * s, orig_h * s)
            }
        };

        let orig_landscape = orig_w > orig_h;
        match preset.pdf_orientation {
            PdfPageOrientation::Auto => {
                if (orig_landscape && w < h) || (!orig_landscape && w > h) {
                    std::mem::swap(&mut w, &mut h);
                }
            }
            PdfPageOrientation::Portrait => {
                if w > h {
                    std::mem::swap(&mut w, &mut h);
                }
            }
            PdfPageOrientation::Landscape => {
                if w < h {
                    std::mem::swap(&mut w, &mut h);
                }
            }
        }
        (w.max(36.0), h.max(36.0))
    }

    /// Vector-preserving PDF -> PDF resize + optional Flate & embedded JPEG compression.
    pub fn resize_and_compress_pdf(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        on_progress(0.08);
        let mut doc = Document::load(input_path)
            .map_err(|e| format!("Failed to load PDF '{}': {e}", input_path.display()))?;

        let pages: Vec<(u32, lopdf::ObjectId)> = doc.get_pages().into_iter().collect();
        let total = pages.len().max(1);
        let margin_pt = preset.pdf_margin_mm.max(0.0) * MM_TO_PT;

        for (idx, (_page_num, page_id)) in pages.iter().enumerate() {
            let (orig_x0, orig_y0, orig_w, orig_h) = Self::get_page_box(&doc, *page_id);
            let (target_w, target_h) = Self::resolve_target_points(orig_w, orig_h, preset);

            let size_changed = (target_w - orig_w).abs() > 0.5
                || (target_h - orig_h).abs() > 0.5
                || margin_pt > 0.1;

            if size_changed {
                let avail_w = (target_w - 2.0 * margin_pt).max(10.0);
                let avail_h = (target_h - 2.0 * margin_pt).max(10.0);
                let sx = avail_w / orig_w.max(1.0);
                let sy = avail_h / orig_h.max(1.0);

                let (scale_x, scale_y) = match preset.pdf_fit_mode {
                    PdfFitMode::Contain => {
                        let s = sx.min(sy);
                        (s, s)
                    }
                    PdfFitMode::Cover => {
                        let s = sx.max(sy);
                        (s, s)
                    }
                    PdfFitMode::Stretch => (sx, sy),
                };

                let drawn_w = orig_w * scale_x;
                let drawn_h = orig_h * scale_y;
                let tx = (target_w - drawn_w) * 0.5 - orig_x0 * scale_x;
                let ty = (target_h - drawn_h) * 0.5 - orig_y0 * scale_y;

                // Wrap page content stream in `q sx 0 0 sy tx ty cm ... Q`
                if let Ok(raw_content) = doc.get_page_content(*page_id) {
                    let prefix = format!(
                        "q\n{:.6} 0 0 {:.6} {:.4} {:.4} cm\n",
                        scale_x, scale_y, tx, ty
                    );
                    let mut wrapped = Vec::with_capacity(prefix.len() + raw_content.len() + 4);
                    wrapped.extend_from_slice(prefix.as_bytes());
                    wrapped.extend_from_slice(&raw_content);
                    wrapped.extend_from_slice(b"\nQ\n");

                    let new_stream = Stream::new(dictionary! {}, wrapped);
                    let content_id = doc.add_object(new_stream);
                    if let Ok(page_dict) = doc.get_object_mut(*page_id).and_then(|o| o.as_dict_mut())
                    {
                        page_dict.set("Contents", Object::Reference(content_id));
                        let new_box = Object::Array(vec![
                            Object::Real(0.0),
                            Object::Real(0.0),
                            Object::Real(target_w),
                            Object::Real(target_h),
                        ]);
                        page_dict.set("MediaBox", new_box.clone());
                        page_dict.set("CropBox", new_box);
                    }
                }
            }

            on_progress(0.10 + 0.55 * ((idx + 1) as f32 / total as f32));
        }

        // Optional embedded JPEG image recompression & downsampling
        if preset.pdf_compress_images {
            Self::compress_embedded_jpegs(&mut doc, preset.pdf_image_quality, preset.pdf_target_dpi);
        }
        on_progress(0.82);

        // Compress all uncompressed PDF streams with Flate
        doc.compress();
        on_progress(0.92);

        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        doc.save(output_path)
            .map_err(|e| format!("Failed to save PDF '{}': {e}", output_path.display()))?;
        on_progress(1.0);
        Ok(())
    }

    fn get_page_box(doc: &Document, page_id: lopdf::ObjectId) -> (f32, f32, f32, f32) {
        let mut current = Some(page_id);
        for _ in 0..8 {
            let Some(id) = current else { break };
            if let Ok(dict) = doc.get_object(id).and_then(|o| o.as_dict()) {
                for key in [b"CropBox".as_slice(), b"MediaBox".as_slice()] {
                    if let Ok(arr) = dict.get(key).and_then(|o| o.as_array()) {
                        if arr.len() == 4 {
                            let vals: Vec<f32> = arr
                                .iter()
                                .map(|v| match v {
                                    Object::Real(r) => *r,
                                    Object::Integer(i) => *i as f32,
                                    _ => 0.0,
                                })
                                .collect();
                            let w = (vals[2] - vals[0]).abs();
                            let h = (vals[3] - vals[1]).abs();
                            if w > 1.0 && h > 1.0 {
                                return (vals[0], vals[1], w, h);
                            }
                        }
                    }
                }
                current = dict.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
            } else {
                break;
            }
        }
        (0.0, 0.0, 595.28, 841.89) // Default A4
    }

    fn compress_embedded_jpegs(doc: &mut Document, quality: u8, target_dpi: u32) {
        let max_px = ((target_dpi.clamp(72, 300) as f32) * 11.7).round() as u32;
        let ids: Vec<lopdf::ObjectId> = doc.objects.keys().copied().collect();

        for id in ids {
            let is_dct_image = doc.objects.get(&id).and_then(|o| o.as_stream().ok()).map(|s| {
                let subtype_ok = s
                    .dict
                    .get(b"Subtype")
                    .ok()
                    .and_then(|v| v.as_name_str().ok())
                    == Some("Image");
                let filter_ok = s
                    .dict
                    .get(b"Filter")
                    .ok()
                    .and_then(|v| v.as_name_str().ok())
                    == Some("DCTDecode");
                subtype_ok && filter_ok
            });

            if is_dct_image != Some(true) {
                continue;
            }

            let raw_bytes = match doc.objects.get(&id).and_then(|o| o.as_stream().ok()) {
                Some(s) => s.content.clone(),
                None => continue,
            };

            if let Ok(mut img) = image::load_from_memory(&raw_bytes) {
                let (w, h) = img.dimensions();
                if w > max_px || h > max_px {
                    img = img.resize(max_px, max_px, FilterType::Triangle);
                }
                let rgb = img.to_rgb8();
                let (nw, nh) = rgb.dimensions();
                let mut out_buf = Cursor::new(Vec::new());
                let mut enc = JpegEncoder::new_with_quality(&mut out_buf, quality.clamp(25, 95));
                if enc.encode_image(&rgb).is_ok() {
                    let compressed = out_buf.into_inner();
                    if compressed.len() < raw_bytes.len() {
                        if let Some(Object::Stream(stream)) = doc.objects.get_mut(&id) {
                            stream.set_plain_content(compressed);
                            stream.dict.set("Width", nw as i64);
                            stream.dict.set("Height", nh as i64);
                            stream.dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
                            stream
                                .dict
                                .set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
                            stream.dict.set("BitsPerComponent", 8);
                        }
                    }
                }
            }
        }
    }

    /// Embeds an image cleanly onto a PDF page using native JPEG stream in `lopdf`.
    pub fn image_to_pdf(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        on_progress(0.15);
        let img = ImageEngine::decode_image(input_path, "")?;
        let img = ImageEngine::apply_transforms(img, preset);
        let rgb = img.to_rgb8();
        let (img_w, img_h) = rgb.dimensions();

        let mut jpeg_buf = Cursor::new(Vec::new());
        let mut enc = JpegEncoder::new_with_quality(&mut jpeg_buf, preset.quality.clamp(40, 100));
        enc.encode_image(&rgb).map_err(|e| e.to_string())?;
        let jpeg_bytes = jpeg_buf.into_inner();
        on_progress(0.55);

        let orig_pt_w = img_w as f32 * 0.75; // 96 DPI -> 72 pt
        let orig_pt_h = img_h as f32 * 0.75;
        let (page_w, page_h) = Self::resolve_target_points(orig_pt_w, orig_pt_h, preset);
        let margin = preset.pdf_margin_mm.max(0.0) * MM_TO_PT;
        let avail_w = (page_w - 2.0 * margin).max(10.0);
        let avail_h = (page_h - 2.0 * margin).max(10.0);

        let sx = avail_w / orig_pt_w.max(1.0);
        let sy = avail_h / orig_pt_h.max(1.0);
        let (draw_w, draw_h) = match preset.pdf_fit_mode {
            PdfFitMode::Contain => {
                let s = sx.min(sy);
                (orig_pt_w * s, orig_pt_h * s)
            }
            PdfFitMode::Cover => {
                let s = sx.max(sy);
                (orig_pt_w * s, orig_pt_h * s)
            }
            PdfFitMode::Stretch => (avail_w, avail_h),
        };
        let dx = (page_w - draw_w) * 0.5;
        let dy = (page_h - draw_h) * 0.5;

        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();

        let img_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Filter" => "DCTDecode",
            },
            jpeg_bytes,
        );
        let img_id = doc.add_object(img_stream);

        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new(
                    "cm",
                    vec![
                        draw_w.into(),
                        0.0.into(),
                        0.0.into(),
                        draw_h.into(),
                        dx.into(),
                        dy.into(),
                    ],
                ),
                Operation::new("Do", vec![Object::Name(b"Im0".to_vec())]),
                Operation::new("Q", vec![]),
            ],
        };
        let encoded_content = content
            .encode()
            .map_err(|e| format!("Failed to encode PDF image stream: {e}"))?;
        let content_id = doc.add_object(Stream::new(dictionary! {}, encoded_content));

        let resources_id = doc.add_object(dictionary! {
            "XObject" => dictionary! {
                "Im0" => img_id,
            }
        });

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.0.into(), 0.0.into(), page_w.into(), page_h.into()],
            "Contents" => content_id,
            "Resources" => resources_id,
        });

        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        };
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);

        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        doc.save(output_path).map_err(|e| e.to_string())?;
        on_progress(1.0);
        Ok(())
    }

    /// Converts plain text / markdown files into a clean multi-page PDF.
    fn text_to_pdf(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        on_progress(0.15);
        let text = std::fs::read_to_string(input_path).map_err(|e| e.to_string())?;
        let (page_w, page_h) = Self::resolve_target_points(595.28, 841.89, preset);
        let margin = (preset.pdf_margin_mm.max(15.0)) * MM_TO_PT;
        let line_height = 14.0f32;
        let max_lines = (((page_h - 2.0 * margin) / line_height).floor() as usize).max(10);

        let mut wrapped_lines: Vec<String> = Vec::new();
        for raw_line in text.lines() {
            if raw_line.is_empty() {
                wrapped_lines.push(String::new());
                continue;
            }
            let chars: Vec<char> = raw_line.chars().collect();
            for chunk in chars.chunks(90) {
                let s: String = chunk
                    .iter()
                    .map(|&c| if c.is_ascii() { c } else { '?' })
                    .collect();
                wrapped_lines.push(s);
            }
        }
        if wrapped_lines.is_empty() {
            wrapped_lines.push(String::new());
        }

        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Courier",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => font_id }
        });

        let mut page_ids = Vec::new();
        for chunk in wrapped_lines.chunks(max_lines) {
            let mut ops = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec![Object::Name(b"F1".to_vec()), 10.into()]),
                Operation::new("TL", vec![line_height.into()]),
                Operation::new("Td", vec![margin.into(), (page_h - margin).into()]),
            ];
            for (i, line) in chunk.iter().enumerate() {
                if i > 0 {
                    ops.push(Operation::new("T*", vec![]));
                }
                ops.push(Operation::new(
                    "Tj",
                    vec![Object::string_literal(line.as_str())],
                ));
            }
            ops.push(Operation::new("ET", vec![]));
            let content = Content { operations: ops };
            let encoded_page = content
                .encode()
                .map_err(|e| format!("Failed to encode PDF text stream: {e}"))?;
            let cid = doc.add_object(Stream::new(dictionary! {}, encoded_page));
            let pid = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.0.into(), 0.0.into(), page_w.into(), page_h.into()],
                "Contents" => cid,
                "Resources" => resources_id,
            });
            page_ids.push(Object::Reference(pid));
        }

        let count = page_ids.len() as i64;
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => page_ids,
                "Count" => count,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.compress();

        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        doc.save(output_path).map_err(|e| e.to_string())?;
        on_progress(1.0);
        Ok(())
    }

    /// Searches for `pdfium.dll` in an optional user-specified path/folder, next to the executable,
    /// in `%LOCALAPPDATA%\AllConvertRust\tools\`, or in the C# repo build.
    pub fn find_pdfium_dll() -> Option<PathBuf> {
        Self::find_pdfium_dll_with_custom("")
    }

    pub fn find_pdfium_dll_with_custom(custom_path: &str) -> Option<PathBuf> {
        if !custom_path.trim().is_empty() {
            let p = PathBuf::from(custom_path.trim());
            if p.is_file() {
                return Some(p);
            }
            if p.is_dir() {
                let direct = p.join("pdfium.dll");
                if direct.is_file() {
                    return Some(direct);
                }
                let in_bin = p.join("bin").join("pdfium.dll");
                if in_bin.is_file() {
                    return Some(in_bin);
                }
            }
        }

        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("pdfium.dll"));
                candidates.push(dir.join("tools").join("pdfium.dll"));
            }
        }
        candidates.push(SettingsStore::tools_dir().join("pdfium.dll"));
        candidates.push(PathBuf::from("pdfium.dll"));
        // Also check sibling C# build output in workspace if running from dev tree
        candidates.push(PathBuf::from(
            r"d:\Projects\AllConvert\src\AllConvert.App\bin\Release\net8.0-windows\win-x64\pdfium.dll",
        ));

        candidates.into_iter().find(|p| p.is_file())
    }

    /// Optional multi-mirror `pdfium.dll` downloader (Windows x64) with live progress and instant cancellation.
    /// Installs to `%LOCALAPPDATA%\AllConvertRust\tools\pdfium.dll`.
    pub fn download_pdfium_with_progress(
        cancel_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
        on_progress: impl Fn(f32, String),
    ) -> Result<PathBuf, String> {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        use std::sync::atomic::Ordering;

        #[cfg(windows)]
        use std::os::windows::process::CommandExt;
        #[cfg(windows)]
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let tools_dir = SettingsStore::tools_dir();
        std::fs::create_dir_all(&tools_dir).map_err(|e| e.to_string())?;
        let dest_dll = tools_dir.join("pdfium.dll");
        let run_id = uuid::Uuid::new_v4().simple().to_string();
        let tgz_path = tools_dir.join(format!("pdfium_{run_id}.tgz"));
        let extract_dir = tools_dir.join(format!("pdfium_extract_{run_id}"));
        let tmp_dll = tools_dir.join(format!("pdfium_{run_id}.dll.tmp"));

        on_progress(0.01, "Connecting...".to_string());

        let ps_script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Add-Type -AssemblyName System.Net.Http; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $mirrors = @( \
                 'https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz', \
                 'https://gh-proxy.com/https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz', \
                 'https://mirror.ghproxy.com/https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz' \
             ); \
             $tgz = '{tgz}'; \
             $ext = '{ext}'; \
             $tmpDll = '{tmp_dll}'; \
             $dest = '{dest}'; \
             $handler = New-Object System.Net.Http.HttpClientHandler; \
             $handler.AllowAutoRedirect = $true; \
             $client = New-Object System.Net.Http.HttpClient($handler); \
             $client.Timeout = [TimeSpan]::FromMinutes(10); \
             $client.DefaultRequestHeaders.UserAgent.ParseAdd('AllConvert-Rust/1.1'); \
             $installed = $false; \
             $round = 0; \
             try {{ \
                 while (-not $installed) {{ \
                     $round++; \
                     for ($mi = 0; $mi -lt $mirrors.Length; $mi++) {{ \
                         $url = $mirrors[$mi]; \
                         $mLabel = ('Mirror ' + ($mi + 1) + '/' + $mirrors.Length + ' (#' + $round + ')'); \
                         [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + '...')); \
                         $resp = $null; \
                         try {{ \
                             $resp = $client.GetAsync($url, [System.Net.Http.HttpCompletionOption]::ResponseHeadersRead).GetAwaiter().GetResult(); \
                             if (-not $resp.IsSuccessStatusCode) {{ \
                                 [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + ' HTTP ' + [int]$resp.StatusCode + ' -> switching...')); \
                                 $resp.Dispose(); \
                                 Start-Sleep -Milliseconds 700; \
                                 continue; \
                             }} \
                             $total = $resp.Content.Headers.ContentLength; \
                             $inStream = $resp.Content.ReadAsStreamAsync().GetAwaiter().GetResult(); \
                             $outStream = [System.IO.File]::Create($tgz); \
                             $buf = New-Object byte[] 65536; \
                             $readTotal = [int64]0; \
                             $lastEmit = [DateTime]::UtcNow.AddSeconds(-1); \
                             try {{ \
                                 while (($n = $inStream.Read($buf, 0, $buf.Length)) -gt 0) {{ \
                                     $outStream.Write($buf, 0, $n); \
                                     $readTotal += $n; \
                                     $now = [DateTime]::UtcNow; \
                                     if (($now - $lastEmit).TotalMilliseconds -ge 150) {{ \
                                         $lastEmit = $now; \
                                         $dlMb = [math]::Round($readTotal / 1MB, 1); \
                                         if ($total -and $total -gt 0) {{ \
                                             $totMb = [math]::Round($total / 1MB, 1); \
                                             $pct = [math]::Min(0.86, ($readTotal / [double]$total) * 0.86); \
                                             [Console]::WriteLine(('PROGRESS|' + $pct.ToString('F3', [Globalization.CultureInfo]::InvariantCulture) + '|' + $mLabel + ' - ' + $dlMb + ' / ' + $totMb + ' MB')); \
                                         }} else {{ \
                                             [Console]::WriteLine(('PROGRESS|0.40|' + $mLabel + ' - ' + $dlMb + ' MB')); \
                                         }} \
                                     }} \
                                 }} \
                             }} finally {{ \
                                 $outStream.Close(); $inStream.Close(); $resp.Dispose(); \
                             }} \
                             [Console]::WriteLine('STAGE|0.90|EXTRACTING'); \
                             if (Test-Path $ext) {{ Remove-Item -Recurse -Force $ext -ErrorAction SilentlyContinue }}; \
                             New-Item -ItemType Directory -Force -Path $ext | Out-Null; \
                             & tar.exe -xzf $tgz -C $ext; \
                             $found = Get-ChildItem -Path $ext -Filter 'pdfium.dll' -Recurse | Select-Object -First 1; \
                             if (-not $found) {{ throw 'pdfium.dll not found in archive'; }} \
                             [Console]::WriteLine('STAGE|0.96|INSTALLING'); \
                             Copy-Item -Force $found.FullName $tmpDll; \
                             Move-Item -Force $tmpDll $dest; \
                             [Console]::WriteLine('STAGE|1.00|DONE'); \
                             $installed = $true; \
                             break; \
                         }} catch {{ \
                             if ($resp) {{ $resp.Dispose() }}; \
                             Remove-Item -Force $tgz -ErrorAction SilentlyContinue; \
                             [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + ' failed -> next mirror...')); \
                             Start-Sleep -Milliseconds 800; \
                         }} \
                     }} \
                     if (-not $installed) {{ Start-Sleep -Seconds 2 }} \
                 }} \
             }} finally {{ \
                 $client.Dispose(); \
                 Remove-Item -Force $tgz -ErrorAction SilentlyContinue; \
                 Remove-Item -Force $tmpDll -ErrorAction SilentlyContinue; \
                 Remove-Item -Recurse -Force $ext -ErrorAction SilentlyContinue; \
             }}",
            tgz = tgz_path.display().to_string().replace('\'', "''"),
            ext = extract_dir.display().to_string().replace('\'', "''"),
            tmp_dll = tmp_dll.display().to_string().replace('\'', "''"),
            dest = dest_dll.display().to_string().replace('\'', "''"),
        );

        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_script,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start PDFium installer: {e}"))?;

        let child_pid = child.id();
        let done_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel_watch = cancel_flag.clone();
        let done_watch = done_flag.clone();
        std::thread::spawn(move || {
            while !done_watch.load(Ordering::Relaxed) {
                if cancel_watch.load(Ordering::Relaxed) {
                    let mut kill = Command::new("taskkill");
                    kill.args(["/F", "/T", "/PID", &child_pid.to_string()]);
                    #[cfg(windows)]
                    kill.creation_flags(CREATE_NO_WINDOW);
                    let _ = kill.status();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        });

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if cancel_flag.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(rest) = line.strip_prefix("PROGRESS|") {
                    let mut parts = rest.splitn(2, '|');
                    if let (Some(p_str), Some(detail)) = (parts.next(), parts.next()) {
                        if let Ok(p) = p_str.parse::<f32>() {
                            on_progress(p.clamp(0.0, 0.99), detail.to_string());
                        }
                    }
                } else if let Some(rest) = line.strip_prefix("STAGE|") {
                    let mut parts = rest.splitn(2, '|');
                    if let (Some(p_str), Some(stage)) = (parts.next(), parts.next()) {
                        if let Ok(p) = p_str.parse::<f32>() {
                            on_progress(p.clamp(0.0, 1.0), stage.to_string());
                        }
                    }
                }
            }
        }

        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        done_flag.store(true, Ordering::Relaxed);

        if cancel_flag.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&tgz_path);
            let _ = std::fs::remove_file(&tmp_dll);
            let _ = std::fs::remove_dir_all(&extract_dir);
            return Err("CANCELED".to_string());
        }

        if out.status.success() && dest_dll.is_file() {
            on_progress(1.0, "DONE".to_string());
            Ok(dest_dll)
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            Err(format!("PDFium download failed: {}", err.trim()))
        }
    }

    /// Renders PDF pages to images using native `pdfium.dll` (zero Ghostscript required!).
    pub fn render_pdf_to_images(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<Vec<PathBuf>, String> {
        Self::render_pdf_to_images_with_custom(input_path, output_path, preset, "", on_progress)
    }

    pub fn render_pdf_to_images_with_custom(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        custom_pdfium_path: &str,
        on_progress: &dyn Fn(f32),
    ) -> Result<Vec<PathBuf>, String> {
        let dll_path = Self::find_pdfium_dll_with_custom(custom_pdfium_path).ok_or_else(|| {
            "pdfium.dll not found. Download via Settings -> External Tools or select your external pdfium.dll file/folder.".to_string()
        })?;

        let _guard = PDFIUM_LOCK.lock().map_err(|e| e.to_string())?;
        let dpi = preset.pdf_target_dpi.clamp(72, 300) as f32;
        let scale = dpi / 72.0;

        let mut outputs = Vec::new();
        unsafe {
            let lib = libloading::Library::new(&dll_path)
                .map_err(|e| format!("Failed to load pdfium.dll: {e}"))?;

            type InitFn = unsafe extern "C" fn();
            type LoadDocFn = unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void;
            type CloseDocFn = unsafe extern "C" fn(*mut c_void);
            type GetPageCountFn = unsafe extern "C" fn(*mut c_void) -> c_int;
            type LoadPageFn = unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void;
            type ClosePageFn = unsafe extern "C" fn(*mut c_void);
            type GetPageWidthFn = unsafe extern "C" fn(*mut c_void) -> c_double;
            type GetPageHeightFn = unsafe extern "C" fn(*mut c_void) -> c_double;
            type BitmapCreateFn = unsafe extern "C" fn(c_int, c_int, c_int) -> *mut c_void;
            type BitmapFillRectFn =
                unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, c_int, u32);
            type RenderPageBitmapFn = unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                c_int,
                c_int,
                c_int,
                c_int,
                c_int,
                c_int,
            );
            type BitmapGetBufferFn = unsafe extern "C" fn(*mut c_void) -> *const u8;
            type BitmapGetStrideFn = unsafe extern "C" fn(*mut c_void) -> c_int;
            type BitmapDestroyFn = unsafe extern "C" fn(*mut c_void);

            let f_init: libloading::Symbol<InitFn> =
                lib.get(b"FPDF_InitLibrary\0").map_err(|e| e.to_string())?;
            let f_load_doc: libloading::Symbol<LoadDocFn> =
                lib.get(b"FPDF_LoadDocument\0").map_err(|e| e.to_string())?;
            let f_close_doc: libloading::Symbol<CloseDocFn> =
                lib.get(b"FPDF_CloseDocument\0").map_err(|e| e.to_string())?;
            let f_page_count: libloading::Symbol<GetPageCountFn> =
                lib.get(b"FPDF_GetPageCount\0").map_err(|e| e.to_string())?;
            let f_load_page: libloading::Symbol<LoadPageFn> =
                lib.get(b"FPDF_LoadPage\0").map_err(|e| e.to_string())?;
            let f_close_page: libloading::Symbol<ClosePageFn> =
                lib.get(b"FPDF_ClosePage\0").map_err(|e| e.to_string())?;
            let f_page_w: libloading::Symbol<GetPageWidthFn> =
                lib.get(b"FPDF_GetPageWidth\0").map_err(|e| e.to_string())?;
            let f_page_h: libloading::Symbol<GetPageHeightFn> =
                lib.get(b"FPDF_GetPageHeight\0").map_err(|e| e.to_string())?;
            let f_bmp_create: libloading::Symbol<BitmapCreateFn> =
                lib.get(b"FPDFBitmap_Create\0").map_err(|e| e.to_string())?;
            let f_bmp_fill: libloading::Symbol<BitmapFillRectFn> =
                lib.get(b"FPDFBitmap_FillRect\0").map_err(|e| e.to_string())?;
            let f_render: libloading::Symbol<RenderPageBitmapFn> =
                lib.get(b"FPDF_RenderPageBitmap\0").map_err(|e| e.to_string())?;
            let f_bmp_buf: libloading::Symbol<BitmapGetBufferFn> =
                lib.get(b"FPDFBitmap_GetBuffer\0").map_err(|e| e.to_string())?;
            let f_bmp_stride: libloading::Symbol<BitmapGetStrideFn> =
                lib.get(b"FPDFBitmap_GetStride\0").map_err(|e| e.to_string())?;
            let f_bmp_destroy: libloading::Symbol<BitmapDestroyFn> =
                lib.get(b"FPDFBitmap_Destroy\0").map_err(|e| e.to_string())?;

            f_init();

            let c_path = CString::new(input_path.to_string_lossy().as_bytes())
                .map_err(|e| e.to_string())?;
            let doc = f_load_doc(c_path.as_ptr(), std::ptr::null());
            if doc.is_null() {
                return Err(format!("PDFium failed to open '{}'", input_path.display()));
            }

            let count = f_page_count(doc).max(0) as usize;
            if count == 0 {
                f_close_doc(doc);
                return Err("PDF contains no pages.".to_string());
            }

            let parent = output_path.parent().unwrap_or_else(|| Path::new("."));
            let stem = output_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "page".to_string());
            let ext = output_path
                .extension()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| preset.output_type.extension().to_string());

            for i in 0..count {
                let page = f_load_page(doc, i as c_int);
                if page.is_null() {
                    continue;
                }
                let pw = ((f_page_w(page) as f32 * scale).round() as i32).max(16);
                let ph = ((f_page_h(page) as f32 * scale).round() as i32).max(16);
                let bmp = f_bmp_create(pw, ph, 1);
                if !bmp.is_null() {
                    // White background (0xFFFFFFFF)
                    f_bmp_fill(bmp, 0, 0, pw, ph, 0xFFFF_FFFF);
                    // FPDF_ANNOT (0x01) | FPDF_LCD_TEXT (0x02)
                    f_render(bmp, page, 0, 0, pw, ph, 0, 0x03);

                    let buf_ptr = f_bmp_buf(bmp);
                    let stride = f_bmp_stride(bmp) as usize;
                    let mut rgba = vec![0u8; (pw as usize) * (ph as usize) * 4];
                    for y in 0..(ph as usize) {
                        let row = std::slice::from_raw_parts(buf_ptr.add(y * stride), (pw as usize) * 4);
                        for x in 0..(pw as usize) {
                            let si = x * 4;
                            let di = (y * (pw as usize) + x) * 4;
                            // PDFium BGRA -> RGBA
                            rgba[di] = row[si + 2];
                            rgba[di + 1] = row[si + 1];
                            rgba[di + 2] = row[si];
                            rgba[di + 3] = row[si + 3];
                        }
                    }
                    f_bmp_destroy(bmp);

                    if let Some(rgba_img) = RgbaImage::from_raw(pw as u32, ph as u32, rgba) {
                        let dyn_img = ImageEngine::apply_transforms(DynamicImage::ImageRgba8(rgba_img), preset);
                        let page_out = if count == 1 {
                            output_path.to_path_buf()
                        } else {
                            parent.join(format!("{stem}_page_{:03}.{ext}", i + 1))
                        };
                        ImageEngine::save_image(&dyn_img, &page_out, preset.output_type, preset.quality)?;
                        outputs.push(page_out);
                    }
                }
                f_close_page(page);
                on_progress((i + 1) as f32 / count as f32);
            }
            f_close_doc(doc);
        }

        Ok(outputs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::OutputType;
    use image::{Rgba, RgbaImage};

    #[test]
    fn image_to_pdf_and_resize_to_a5() {
        let dir = tempfile::tempdir().unwrap();
        let img_path = dir.path().join("photo.png");
        let pdf_path = dir.path().join("photo.pdf");
        let a5_path = dir.path().join("photo_a5.pdf");

        RgbaImage::from_pixel(400, 300, Rgba([16, 185, 129, 255]))
            .save(&img_path)
            .unwrap();

        let to_pdf = ConversionPreset {
            output_type: OutputType::Pdf,
            pdf_page_size_mode: PdfPageSizeMode::A4,
            ..Default::default()
        };
        PdfEngine::convert_to_pdf(&img_path, &pdf_path, &to_pdf, &|_| {}).unwrap();
        assert!(pdf_path.exists());

        let resize_a5 = ConversionPreset {
            output_type: OutputType::Pdf,
            pdf_page_size_mode: PdfPageSizeMode::A5,
            pdf_orientation: PdfPageOrientation::Portrait,
            pdf_compress_images: true,
            pdf_image_quality: 60,
            ..Default::default()
        };
        PdfEngine::convert_to_pdf(&pdf_path, &a5_path, &resize_a5, &|_| {}).unwrap();
        assert!(a5_path.exists());

        let loaded = Document::load(&a5_path).unwrap();
        let pages = loaded.get_pages();
        assert_eq!(pages.len(), 1);
        let (_, pid) = pages.into_iter().next().unwrap();
        let (_, _, w, h) = PdfEngine::get_page_box(&loaded, pid);
        // A5 portrait: ~419.5 x 595.3 pt
        assert!((w - 419.53).abs() < 2.0, "unexpected width {w}");
        assert!((h - 595.28).abs() < 2.0, "unexpected height {h}");
    }
}
