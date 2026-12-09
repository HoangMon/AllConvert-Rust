use crate::engines::ffmpeg_engine::FfmpegEngine;
use crate::models::{ConversionPreset, OutputType};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, RgbImage, RgbaImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct ImageEngine;

impl ImageEngine {
    pub fn convert(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        Self::convert_with_ffmpeg(input_path, output_path, preset, "", on_progress)
    }

    pub fn convert_with_ffmpeg(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        custom_ffmpeg_path: &str,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        on_progress(0.1);
        let img = Self::decode_image(input_path, custom_ffmpeg_path)?;
        on_progress(0.4);

        let transformed = Self::apply_transforms(img, preset);
        on_progress(0.7);

        Self::save_image(&transformed, output_path, preset.output_type, preset.quality)?;
        on_progress(1.0);
        Ok(())
    }

    /// Universal image decoder supporting standard formats, PSD, Camera RAW (CR2/NEF/ARW/DNG/...),
    /// HEIC/HEIF/AVIF (via Windows WIC or FFmpeg), TGA, QOI, EXR, HDR, and PNM.
    pub fn decode_image(
        input_path: &Path,
        custom_ffmpeg_path: &str,
    ) -> Result<DynamicImage, String> {
        let ext = input_path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "psd" => Self::decode_psd(input_path),
            "dng" | "cr2" | "nef" | "arw" | "orf" | "rw2" | "pef" | "raf" | "srw" | "kdc"
            | "mrw" | "nrw" => Self::decode_raw(input_path),
            "heic" | "heif" | "avif" => {
                // Try Windows WIC first (zero external tool if Windows HEIF/AV1 extension is installed),
                // then fall back to FFmpeg pipe decode.
                Self::decode_via_windows_wic(input_path)
                    .or_else(|wic_err| {
                        Self::decode_via_ffmpeg(input_path, custom_ffmpeg_path).map_err(|ff_err| {
                            format!(
                                "Failed to decode '{}'. Windows WIC: {wic_err} | FFmpeg: {ff_err}",
                                input_path.display()
                            )
                        })
                    })
            }
            _ => image::open(input_path).or_else(|orig_err| {
                // Graceful fallback to FFmpeg for exotic codecs
                Self::decode_via_ffmpeg(input_path, custom_ffmpeg_path).map_err(|_| {
                    format!(
                        "Failed to decode image '{}': {orig_err}",
                        input_path.display()
                    )
                })
            }),
        }
    }

    fn decode_psd(input_path: &Path) -> Result<DynamicImage, String> {
        let bytes = std::fs::read(input_path)
            .map_err(|e| format!("Failed to read PSD '{}': {e}", input_path.display()))?;
        let psd = psd::Psd::from_bytes(&bytes)
            .map_err(|e| format!("Failed to parse PSD '{}': {e}", input_path.display()))?;
        let rgba = psd.rgba();
        let img = RgbaImage::from_raw(psd.width(), psd.height(), rgba)
            .ok_or_else(|| "Invalid PSD pixel buffer dimensions".to_string())?;
        Ok(DynamicImage::ImageRgba8(img))
    }

    /// Pure-Rust Camera RAW decoder using `rawloader` with white balance, bilinear Bayer demosaic, and sRGB gamma.
    fn decode_raw(input_path: &Path) -> Result<DynamicImage, String> {
        let raw = rawloader::decode_file(input_path)
            .map_err(|e| format!("Failed to decode RAW '{}': {e}", input_path.display()))?;

        let width = raw.width;
        let height = raw.height;
        if width < 2 || height < 2 {
            return Err("RAW image dimensions too small".to_string());
        }

        let wb = raw.wb_coeffs;
        let wb_r = if wb[0].is_finite() && wb[0] > 0.0 { wb[0] } else { 1.0 };
        let wb_g = if wb[1].is_finite() && wb[1] > 0.0 { wb[1] } else { 1.0 };
        let wb_b = if wb[2].is_finite() && wb[2] > 0.0 { wb[2] } else { 1.0 };
        let wb_norm = wb_r.min(wb_g).min(wb_b).max(0.001);
        let gain = [wb_r / wb_norm, wb_g / wb_norm, wb_b / wb_norm];

        let to_srgb = |v: f32| -> u8 {
            let c = v.clamp(0.0, 1.0);
            let g = if c <= 0.003_130_8 {
                c * 12.92
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            };
            (g.clamp(0.0, 1.0) * 255.0).round() as u8
        };

        match raw.data {
            rawloader::RawImageData::Integer(data) => {
                if raw.cpp == 3 && data.len() >= width * height * 3 {
                    let white = (raw.whitelevels[0] as f32).max(255.0);
                    let black = raw.blacklevels[0] as f32;
                    let denom = (white - black).max(1.0);
                    let mut rgb = RgbImage::new(width as u32, height as u32);
                    for y in 0..height {
                        for x in 0..width {
                            let i = (y * width + x) * 3;
                            let r = ((data[i] as f32 - black) / denom) * gain[0];
                            let g = ((data[i + 1] as f32 - black) / denom) * gain[1];
                            let b = ((data[i + 2] as f32 - black) / denom) * gain[2];
                            rgb.put_pixel(x as u32, y as u32, image::Rgb([to_srgb(r), to_srgb(g), to_srgb(b)]));
                        }
                    }
                    return Ok(DynamicImage::ImageRgb8(rgb));
                }

                // Single-channel CFA Bayer demosaic
                let cfa = raw.cfa;
                let mut norm = vec![0.0f32; width * height];
                for y in 0..height {
                    for x in 0..width {
                        let c = cfa.color_at(y, x).min(3);
                        let black = raw.blacklevels[c] as f32;
                        let white = (raw.whitelevels[c] as f32).max(black + 1.0);
                        let g_idx = match c {
                            0 => 0,
                            2 => 2,
                            _ => 1,
                        };
                        let v = ((data[y * width + x] as f32 - black) / (white - black)) * gain[g_idx];
                        norm[y * width + x] = v.clamp(0.0, 1.0);
                    }
                }

                let mut rgb = RgbImage::new(width as u32, height as u32);
                for y in 0..height {
                    for x in 0..width {
                        let mut sum = [0.0f32; 3];
                        let mut cnt = [0.0f32; 3];
                        let y0 = y.saturating_sub(1);
                        let y1 = (y + 1).min(height - 1);
                        let x0 = x.saturating_sub(1);
                        let x1 = (x + 1).min(width - 1);
                        for ny in y0..=y1 {
                            for nx in x0..=x1 {
                                let ch = match cfa.color_at(ny, nx) {
                                    0 => 0,
                                    2 => 2,
                                    _ => 1,
                                };
                                sum[ch] += norm[ny * width + nx];
                                cnt[ch] += 1.0;
                            }
                        }
                        let r = if cnt[0] > 0.0 { sum[0] / cnt[0] } else { norm[y * width + x] };
                        let g = if cnt[1] > 0.0 { sum[1] / cnt[1] } else { norm[y * width + x] };
                        let b = if cnt[2] > 0.0 { sum[2] / cnt[2] } else { norm[y * width + x] };
                        rgb.put_pixel(x as u32, y as u32, image::Rgb([to_srgb(r), to_srgb(g), to_srgb(b)]));
                    }
                }
                Ok(DynamicImage::ImageRgb8(rgb))
            }
            rawloader::RawImageData::Float(data) => {
                let mut rgb = RgbImage::new(width as u32, height as u32);
                for y in 0..height {
                    for x in 0..width {
                        let v = data[y * width + x].clamp(0.0, 1.0);
                        let u = to_srgb(v);
                        rgb.put_pixel(x as u32, y as u32, image::Rgb([u, u, u]));
                    }
                }
                Ok(DynamicImage::ImageRgb8(rgb))
            }
        }
    }

    fn decode_via_windows_wic(input_path: &Path) -> Result<DynamicImage, String> {
        #[cfg(windows)]
        {
            let tmp_png = std::env::temp_dir()
                .join(format!("allconvert_wic_{}.png", uuid::Uuid::new_v4()));
            let ps = format!(
                "$ErrorActionPreference='Stop'; \
                 Add-Type -AssemblyName PresentationCore; \
                 $uri = New-Object System.Uri('{}'); \
                 $dec = [System.Windows.Media.Imaging.BitmapDecoder]::Create($uri, [System.Windows.Media.Imaging.BitmapCreateOptions]::PreservePixelFormat, [System.Windows.Media.Imaging.BitmapCacheOption]::OnLoad); \
                 $enc = New-Object System.Windows.Media.Imaging.PngBitmapEncoder; \
                 $enc.Frames.Add($dec.Frames[0]); \
                 $fs = [System.IO.File]::Open('{}', [System.IO.FileMode]::Create); \
                 try {{ $enc.Save($fs) }} finally {{ $fs.Close() }}",
                input_path.display().to_string().replace('\'', "''"),
                tmp_png.display().to_string().replace('\'', "''"),
            );
            let mut cmd = Command::new("powershell");
            cmd.args(["-NoProfile", "-Command", &ps])
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .creation_flags(CREATE_NO_WINDOW);
            let out = cmd.output().map_err(|e| e.to_string())?;
            if out.status.success() && tmp_png.is_file() {
                let decoded = image::open(&tmp_png).map_err(|e| e.to_string());
                let _ = std::fs::remove_file(&tmp_png);
                return decoded;
            }
            let _ = std::fs::remove_file(&tmp_png);
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
        #[cfg(not(windows))]
        {
            let _ = input_path;
            Err("Windows WIC unavailable".to_string())
        }
    }

    fn decode_via_ffmpeg(
        input_path: &Path,
        custom_ffmpeg_path: &str,
    ) -> Result<DynamicImage, String> {
        let ffmpeg = FfmpegEngine::find_ffmpeg(custom_ffmpeg_path)
            .ok_or_else(|| "FFmpeg not installed".to_string())?;
        let mut cmd = Command::new(ffmpeg);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &input_path.to_string_lossy(),
            "-frames:v",
            "1",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().map_err(|e| e.to_string())?;
        if out.status.success() && !out.stdout.is_empty() {
            image::load_from_memory_with_format(&out.stdout, ImageFormat::Png)
                .map_err(|e| e.to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    pub fn apply_transforms(mut img: DynamicImage, preset: &ConversionPreset) -> DynamicImage {
        let rot = preset.rotation_degrees.rem_euclid(360);
        img = match rot {
            90 => img.rotate90(),
            180 => img.rotate180(),
            270 => img.rotate270(),
            _ => img,
        };

        let scale = preset.scale_percent;
        if (scale - 100.0).abs() > 0.1 && scale > 1.0 {
            let (w, h) = img.dimensions();
            let new_w = ((w as f32 * scale / 100.0).round() as u32).max(1);
            let new_h = ((h as f32 * scale / 100.0).round() as u32).max(1);
            img = img.resize_exact(new_w, new_h, FilterType::Lanczos3);
        }
        img
    }

    pub fn save_image(
        img: &DynamicImage,
        output_path: &Path,
        output_type: OutputType,
        quality: u8,
    ) -> Result<(), String> {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        match output_type {
            OutputType::Jpg => {
                let rgb = img.to_rgb8();
                let file = File::create(output_path).map_err(|e| e.to_string())?;
                let writer = BufWriter::new(file);
                let mut enc = JpegEncoder::new_with_quality(writer, quality.clamp(1, 100));
                enc.encode_image(&rgb).map_err(|e| e.to_string())?;
                Ok(())
            }
            OutputType::Png => img
                .save_with_format(output_path, ImageFormat::Png)
                .map_err(|e| e.to_string()),
            OutputType::Webp => Self::save_lossy_webp(img, output_path, quality),
            OutputType::Bmp => img
                .to_rgb8()
                .save_with_format(output_path, ImageFormat::Bmp)
                .map_err(|e| e.to_string()),
            OutputType::Tiff => img
                .save_with_format(output_path, ImageFormat::Tiff)
                .map_err(|e| e.to_string()),
            OutputType::Gif => img
                .save_with_format(output_path, ImageFormat::Gif)
                .map_err(|e| e.to_string()),
            OutputType::Ico => Self::save_multi_size_ico(img, output_path),
            _ => Err(format!(
                "ImageEngine does not handle output format {:?}",
                output_type
            )),
        }
    }

    /// Deep lossy WebP compression via Google `libwebp` (or lossless when quality == 100).
    fn save_lossy_webp(img: &DynamicImage, output_path: &Path, quality: u8) -> Result<(), String> {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let encoder = webp::Encoder::from_rgba(rgba.as_raw(), w, h);
        let mem = if quality >= 100 {
            encoder.encode_lossless()
        } else {
            encoder.encode(quality.clamp(1, 99) as f32)
        };
        std::fs::write(output_path, &*mem).map_err(|e| e.to_string())
    }

    /// Generates a crisp multi-resolution Windows `.ico` (16, 24, 32, 48, 64, 128, 256 px).
    fn save_multi_size_ico(img: &DynamicImage, output_path: &Path) -> Result<(), String> {
        let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
        let (orig_w, orig_h) = img.dimensions();
        let max_dim = orig_w.max(orig_h);

        let sizes: Vec<u32> = [16, 24, 32, 48, 64, 128, 256]
            .into_iter()
            .filter(|&s| s <= max_dim.max(32))
            .collect();

        for size in sizes {
            let resized = img.resize(size, size, FilterType::Lanczos3);
            let rgba = resized.to_rgba8();
            let (rw, rh) = rgba.dimensions();
            let mut square = vec![0u8; (size * size * 4) as usize];
            let ox = (size - rw) / 2;
            let oy = (size - rh) / 2;
            for y in 0..rh {
                for x in 0..rw {
                    let src_px = rgba.get_pixel(x, y);
                    let dst_idx = (((oy + y) * size + (ox + x)) * 4) as usize;
                    square[dst_idx..dst_idx + 4].copy_from_slice(&src_px.0);
                }
            }
            let icon_img = ico::IconImage::from_rgba_data(size, size, square);
            let entry = ico::IconDirEntry::encode(&icon_img).map_err(|e| e.to_string())?;
            icon_dir.add_entry(entry);
        }

        let file = File::create(output_path).map_err(|e| e.to_string())?;
        icon_dir.write(file).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn converts_png_to_jpg_lossy_webp_and_ico() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("sample.png");
        let mut img = RgbaImage::new(256, 256);
        let mut seed: u32 = 0x1234_5678;
        for y in 0..256 {
            for x in 0..256 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let r = ((seed >> 16) & 0xFF) as u8;
                let g = ((seed >> 8) & 0xFF) as u8;
                let b = (seed & 0xFF) as u8;
                img.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
        img.save(&src).unwrap();

        let webp_q60 = dir.path().join("out_q60.webp");
        let webp_lossless = dir.path().join("out_lossless.webp");
        ImageEngine::convert(
            &src,
            &webp_q60,
            &ConversionPreset {
                output_type: OutputType::Webp,
                quality: 60,
                ..Default::default()
            },
            &|_| {},
        )
        .unwrap();
        ImageEngine::convert(
            &src,
            &webp_lossless,
            &ConversionPreset {
                output_type: OutputType::Webp,
                quality: 100,
                ..Default::default()
            },
            &|_| {},
        )
        .unwrap();
        assert!(
            std::fs::metadata(&webp_q60).unwrap().len()
                < std::fs::metadata(&webp_lossless).unwrap().len()
        );

        for (ext, ot) in [("jpg", OutputType::Jpg), ("ico", OutputType::Ico)] {
            let dst = dir.path().join(format!("out.{ext}"));
            let preset = ConversionPreset {
                output_type: ot,
                scale_percent: 50.0,
                quality: 80,
                ..Default::default()
            };
            ImageEngine::convert(&src, &dst, &preset, &|_| {}).unwrap();
            assert!(dst.exists());
            assert!(std::fs::metadata(&dst).unwrap().len() > 0);
        }
    }
}
