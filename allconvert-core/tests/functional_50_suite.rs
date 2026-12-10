use allconvert_core::donut::{DonutFace, DonutGeometry, DonutProfileSelector, RadialWheelConfig};
use allconvert_core::engines::ffmpeg_engine::FfmpegEngine;
use allconvert_core::engines::image_engine::ImageEngine;
use allconvert_core::engines::pdf_engine::PdfEngine;
use allconvert_core::i18n::{tr, Lang};
use allconvert_core::models::{
    category_for_extension, default_presets, AppSettings, ConversionPreset, FileCategory,
    HardwareAccelerationMode, InputPostConversionAction, JobStatus, OutputType, PdfFitMode,
    PdfPageOrientation, PdfPageSizeMode,
};
use allconvert_core::queue::ConversionManager;
use allconvert_core::settings::SettingsStore;
use allconvert_core::template::OutputPathTemplateEngine;
use allconvert_core::windows_integration::WindowsIntegration;
use image::{GenericImageView, ImageFormat, Rgba, RgbaImage};
use lopdf::Document;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn make_noisy_png(dir: &Path, name: &str, w: u32, h: u32) -> PathBuf {
    let path = dir.join(name);
    let mut img = RgbaImage::new(w, h);
    let mut seed: u32 = 0xCAFE_BABE;
    for y in 0..h {
        for x in 0..w {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            img.put_pixel(
                x,
                y,
                Rgba([
                    ((seed >> 16) & 0xFF) as u8,
                    ((seed >> 8) & 0xFF) as u8,
                    (seed & 0xFF) as u8,
                    255,
                ]),
            );
        }
    }
    img.save(&path).unwrap();
    path
}

// ==================== GROUP 1: IMAGE ENGINE (TC-01..TC-12) ====================

#[test]
fn tc_01_png_to_jpg_valid() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 160, 120);
    let dst = dir.path().join("out.jpg");
    let p = ConversionPreset { output_type: OutputType::Jpg, quality: 85, ..Default::default() };
    ImageEngine::convert(&src, &dst, &p, &|_| {}).unwrap();
    let decoded = image::open(&dst).unwrap();
    assert_eq!(decoded.dimensions(), (160, 120));
}

#[test]
fn tc_02_png_to_webp_lossy_smaller_than_lossless() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 200, 200);
    let lossy = dir.path().join("lossy.webp");
    let lossless = dir.path().join("lossless.webp");
    ImageEngine::convert(&src, &lossy, &ConversionPreset { output_type: OutputType::Webp, quality: 60, ..Default::default() }, &|_| {}).unwrap();
    ImageEngine::convert(&src, &lossless, &ConversionPreset { output_type: OutputType::Webp, quality: 100, ..Default::default() }, &|_| {}).unwrap();
    assert!(std::fs::metadata(&lossy).unwrap().len() < std::fs::metadata(&lossless).unwrap().len());
}

#[test]
fn tc_03_png_to_webp_lossless_exact_dimensions() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 96, 64);
    let dst = dir.path().join("out.webp");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Webp, quality: 100, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (96, 64));
}

#[test]
fn tc_04_png_to_multisize_ico() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "icon.png", 256, 256);
    let dst = dir.path().join("app.ico");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Ico, ..Default::default() }, &|_| {}).unwrap();
    let file = std::fs::File::open(&dst).unwrap();
    let icon_dir = ico::IconDir::read(file).unwrap();
    assert!(icon_dir.entries().len() >= 5);
}

#[test]
fn tc_05_png_to_bmp() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 80, 60);
    let dst = dir.path().join("out.bmp");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Bmp, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (80, 60));
}

#[test]
fn tc_06_png_to_tiff() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 80, 60);
    let dst = dir.path().join("out.tiff");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Tiff, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (80, 60));
}

#[test]
fn tc_07_png_to_gif() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 80, 60);
    let dst = dir.path().join("out.gif");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Gif, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (80, 60));
}

#[test]
fn tc_08_image_scale_50_percent() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 200, 100);
    let dst = dir.path().join("half.png");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Png, scale_percent: 50.0, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (100, 50));
}

#[test]
fn tc_09_image_scale_200_percent() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 100, 80);
    let dst = dir.path().join("double.png");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Png, scale_percent: 200.0, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (200, 160));
}

#[test]
fn tc_10_image_rotate_90_cw() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 200, 100);
    let dst = dir.path().join("rot90.png");
    ImageEngine::convert(&src, &dst, &ConversionPreset { output_type: OutputType::Png, rotation_degrees: 90, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&dst).unwrap().dimensions(), (100, 200));
}

#[test]
fn tc_11_image_rotate_180_and_270() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "in.png", 160, 90);
    let r180 = dir.path().join("r180.png");
    let r270 = dir.path().join("r270.png");
    ImageEngine::convert(&src, &r180, &ConversionPreset { output_type: OutputType::Png, rotation_degrees: 180, ..Default::default() }, &|_| {}).unwrap();
    ImageEngine::convert(&src, &r270, &ConversionPreset { output_type: OutputType::Png, rotation_degrees: 270, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(image::open(&r180).unwrap().dimensions(), (160, 90));
    assert_eq!(image::open(&r270).unwrap().dimensions(), (90, 160));
}

#[test]
fn tc_12_rare_formats_tga_qoi_to_png() {
    let dir = tempfile::tempdir().unwrap();
    let base = RgbaImage::from_pixel(64, 48, Rgba([12, 160, 220, 255]));
    let tga = dir.path().join("sample.tga");
    let qoi = dir.path().join("sample.qoi");
    base.save_with_format(&tga, ImageFormat::Tga).unwrap();
    base.save_with_format(&qoi, ImageFormat::Qoi).unwrap();

    let out1 = dir.path().join("from_tga.png");
    let out2 = dir.path().join("from_qoi.png");
    let p = ConversionPreset { output_type: OutputType::Png, ..Default::default() };
    ImageEngine::convert(&tga, &out1, &p, &|_| {}).unwrap();
    ImageEngine::convert(&qoi, &out2, &p, &|_| {}).unwrap();
    assert_eq!(image::open(&out1).unwrap().dimensions(), (64, 48));
    assert_eq!(image::open(&out2).unwrap().dimensions(), (64, 48));
}

// ==================== GROUP 2: PDF ENGINE (TC-13..TC-22) ====================

fn pdf_page_dims(path: &Path) -> (f32, f32) {
    let doc = Document::load(path).unwrap();
    let (_, pid) = doc.get_pages().into_iter().next().unwrap();
    let dict = doc.get_object(pid).unwrap().as_dict().unwrap();
    let arr = dict.get(b"MediaBox").unwrap().as_array().unwrap();
    let vals: Vec<f32> = arr.iter().map(|o| match o {
        lopdf::Object::Real(r) => *r,
        lopdf::Object::Integer(i) => *i as f32,
        _ => 0.0,
    }).collect();
    ((vals[2] - vals[0]).abs(), (vals[3] - vals[1]).abs())
}

#[test]
fn tc_13_image_to_pdf_a4() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "doc.png", 300, 400);
    let dst = dir.path().join("doc.pdf");
    let p = ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() };
    PdfEngine::convert_to_pdf(&src, &dst, &p, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&dst);
    assert!((w - 595.28).abs() < 2.0 && (h - 841.89).abs() < 2.0);
}

#[test]
fn tc_14_text_to_multipage_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("notes.txt");
    let content = (0..120).map(|i| format!("Line {i}: AllConvert Rust academic test line")).collect::<Vec<_>>().join("\n");
    std::fs::write(&src, content).unwrap();
    let dst = dir.path().join("notes.pdf");
    PdfEngine::convert_to_pdf(&src, &dst, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, ..Default::default() }, &|_| {}).unwrap();
    let doc = Document::load(&dst).unwrap();
    assert!(doc.get_pages().len() >= 2);
}

#[test]
fn tc_15_markdown_to_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("readme.md");
    std::fs::write(&src, "# Heading\n\nParagraph text in markdown.").unwrap();
    let dst = dir.path().join("readme.pdf");
    PdfEngine::convert_to_pdf(&src, &dst, &ConversionPreset { output_type: OutputType::Pdf, ..Default::default() }, &|_| {}).unwrap();
    assert!(dst.exists() && std::fs::metadata(&dst).unwrap().len() > 100);
}

#[test]
fn tc_16_pdf_resize_to_a4() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "p.png", 400, 600);
    let p1 = dir.path().join("p1.pdf");
    let p2 = dir.path().join("p2_a4.pdf");
    PdfEngine::convert_to_pdf(&img, &p1, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::Letter, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p1, &p2, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() }, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&p2);
    assert!((w - 595.28).abs() < 2.0 && (h - 841.89).abs() < 2.0);
}

#[test]
fn tc_17_pdf_resize_to_a5_portrait() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "p.png", 300, 400);
    let p1 = dir.path().join("p1.pdf");
    let p2 = dir.path().join("p2_a5.pdf");
    PdfEngine::convert_to_pdf(&img, &p1, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p1, &p2, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A5, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() }, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&p2);
    assert!((w - 419.53).abs() < 2.0 && (h - 595.28).abs() < 2.0);
}

#[test]
fn tc_18_pdf_resize_to_a3_landscape() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "p.png", 400, 300);
    let p1 = dir.path().join("p1.pdf");
    let p2 = dir.path().join("p2_a3.pdf");
    PdfEngine::convert_to_pdf(&img, &p1, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p1, &p2, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A3, pdf_orientation: PdfPageOrientation::Landscape, ..Default::default() }, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&p2);
    assert!((w - 1190.55).abs() < 2.0 && (h - 841.89).abs() < 2.0);
}

#[test]
fn tc_19_pdf_resize_letter_and_legal() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "p.png", 300, 400);
    let p_let = dir.path().join("letter.pdf");
    let p_leg = dir.path().join("legal.pdf");
    PdfEngine::convert_to_pdf(&img, &p_let, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::Letter, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p_let, &p_leg, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::Legal, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() }, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&p_leg);
    assert!((w - 612.0).abs() < 2.0 && (h - 1008.0).abs() < 2.0);
}

#[test]
fn tc_20_pdf_resize_custom_mm() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "p.png", 300, 400);
    let p1 = dir.path().join("p1.pdf");
    let p2 = dir.path().join("custom.pdf");
    PdfEngine::convert_to_pdf(&img, &p1, &ConversionPreset { output_type: OutputType::Pdf, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p1, &p2, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::CustomMm, pdf_custom_width_mm: 100.0, pdf_custom_height_mm: 150.0, pdf_orientation: PdfPageOrientation::Portrait, ..Default::default() }, &|_| {}).unwrap();
    let (w, h) = pdf_page_dims(&p2);
    assert!((w - 283.46).abs() < 2.0 && (h - 425.20).abs() < 2.0);
}

#[test]
fn tc_21_pdf_scale_50_and_compress_jpegs() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "big.png", 600, 600);
    let p1 = dir.path().join("orig.pdf");
    let p2 = dir.path().join("compressed.pdf");
    PdfEngine::convert_to_pdf(&img, &p1, &ConversionPreset { output_type: OutputType::Pdf, quality: 95, pdf_page_size_mode: PdfPageSizeMode::A4, ..Default::default() }, &|_| {}).unwrap();
    PdfEngine::convert_to_pdf(&p1, &p2, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::ScalePercent, pdf_scale_percent: 50.0, pdf_compress_images: true, pdf_image_quality: 40, pdf_fit_mode: PdfFitMode::Contain, ..Default::default() }, &|_| {}).unwrap();
    let (w1, h1) = pdf_page_dims(&p1);
    let (w2, h2) = pdf_page_dims(&p2);
    assert!((w2 - w1 * 0.5).abs() < 2.0 && (h2 - h1 * 0.5).abs() < 2.0);
    assert!(std::fs::metadata(&p2).unwrap().len() < std::fs::metadata(&p1).unwrap().len());
}

#[test]
fn tc_22_pdf_to_png_native_pdfium() {
    let dir = tempfile::tempdir().unwrap();
    let img = make_noisy_png(dir.path(), "src.png", 200, 200);
    let pdf = dir.path().join("src.pdf");
    let out_png = dir.path().join("rendered.png");
    PdfEngine::convert_to_pdf(&img, &pdf, &ConversionPreset { output_type: OutputType::Pdf, pdf_page_size_mode: PdfPageSizeMode::A4, ..Default::default() }, &|_| {}).unwrap();
    let pages = PdfEngine::render_pdf_to_images(&pdf, &out_png, &ConversionPreset { output_type: OutputType::Png, pdf_target_dpi: 96, ..Default::default() }, &|_| {}).unwrap();
    assert_eq!(pages.len(), 1);
    assert!(out_png.is_file());
    let (rw, rh) = image::open(&out_png).unwrap().dimensions();
    assert!(rw > 200 && rh > 200);
}

// ==================== GROUP 3: FFMPEG ENGINE (TC-23..TC-28) ====================

#[test]
fn tc_23_ffmpeg_mp3_args() {
    let p = ConversionPreset { output_type: OutputType::Mp3, audio_bitrate_kbps: 256, ..Default::default() };
    let args = FfmpegEngine::build_args(Path::new("a.wav"), Path::new("a.mp3"), &p, HardwareAccelerationMode::Auto);
    assert!(args.contains(&"-vn".to_string()));
    assert!(args.contains(&"libmp3lame".to_string()));
    assert!(args.contains(&"256k".to_string()));
}

#[test]
fn tc_24_ffmpeg_audio_speed_and_pitch() {
    let p = ConversionPreset { output_type: OutputType::Mp3, audio_speed: 1.5, audio_pitch_semitones: 2.0, ..Default::default() };
    let args = FfmpegEngine::build_args(Path::new("a.mp3"), Path::new("b.mp3"), &p, HardwareAccelerationMode::None);
    assert!(args.iter().any(|a| a.contains("atempo=1.500") && a.contains("asetrate=44100")));
}

#[test]
fn tc_25_ffmpeg_flac_and_wav_lossless() {
    let flac = FfmpegEngine::build_args(Path::new("a.mp3"), Path::new("a.flac"), &ConversionPreset { output_type: OutputType::Flac, ..Default::default() }, HardwareAccelerationMode::None);
    let wav = FfmpegEngine::build_args(Path::new("a.mp3"), Path::new("a.wav"), &ConversionPreset { output_type: OutputType::Wav, ..Default::default() }, HardwareAccelerationMode::None);
    assert!(flac.contains(&"flac".to_string()));
    assert!(wav.contains(&"pcm_s16le".to_string()));
}

#[test]
fn tc_26_ffmpeg_video_hw_acceleration_modes() {
    let p = ConversionPreset { output_type: OutputType::Mp4, video_crf: 21, ..Default::default() };
    let nv = FfmpegEngine::build_args(Path::new("v.mkv"), Path::new("v.mp4"), &p, HardwareAccelerationMode::Nvenc);
    let amf = FfmpegEngine::build_args(Path::new("v.mkv"), Path::new("v.mp4"), &p, HardwareAccelerationMode::Amf);
    let qsv = FfmpegEngine::build_args(Path::new("v.mkv"), Path::new("v.mp4"), &p, HardwareAccelerationMode::Qsv);
    let cpu = FfmpegEngine::build_args(Path::new("v.mkv"), Path::new("v.mp4"), &p, HardwareAccelerationMode::None);
    assert!(nv.contains(&"h264_nvenc".to_string()));
    assert!(amf.contains(&"h264_amf".to_string()));
    assert!(qsv.contains(&"h264_qsv".to_string()));
    assert!(cpu.contains(&"libx264".to_string()) && cpu.contains(&"21".to_string()));
}

#[test]
fn tc_27_ffmpeg_video_to_gif_palette() {
    let p = ConversionPreset { output_type: OutputType::Gif, video_fps: 12, scale_percent: 50.0, ..Default::default() };
    let args = FfmpegEngine::build_args(Path::new("v.mp4"), Path::new("v.gif"), &p, HardwareAccelerationMode::Auto);
    assert!(args.iter().any(|a| a.contains("fps=12") && a.contains("palettegen") && a.contains("paletteuse")));
}

#[test]
fn tc_28_ffmpeg_custom_args_and_rotation() {
    let p = ConversionPreset { output_type: OutputType::Mp4, rotation_degrees: 90, custom_ffmpeg_args: "-movflags +faststart".into(), ..Default::default() };
    let args = FfmpegEngine::build_args(Path::new("v.mp4"), Path::new("o.mp4"), &p, HardwareAccelerationMode::None);
    assert!(args.iter().any(|a| a.contains("transpose=1")));
    assert!(args.contains(&"-movflags".to_string()) && args.contains(&"+faststart".to_string()));
}

// ==================== GROUP 4: TEMPLATE ENGINE (TC-29..TC-34) ====================

#[test]
fn tc_29_template_default_path() {
    let out = OutputPathTemplateEngine::resolve("(p)(f).(o)", Path::new(r"C:\Data\img.png"), "jpg", 1, 1);
    assert_eq!(out, PathBuf::from(r"C:\Data\img.jpg"));
}

#[test]
fn tc_30_template_uppercase_tokens() {
    let out = OutputPathTemplateEngine::resolve("(p)(F)_(I)_(O).(o)", Path::new(r"C:\Data\photo.png"), "webp", 1, 1);
    assert_eq!(out, PathBuf::from(r"C:\Data\PHOTO_PNG_WEBP.webp"));
}

#[test]
fn tc_31_template_parent_grandparent_dirs() {
    let out = OutputPathTemplateEngine::resolve("(p)(d1)_(d0)_(f).(o)", Path::new(r"C:\Root\2026\Trips\pic.jpg"), "png", 1, 1);
    assert_eq!(out, PathBuf::from(r"C:\Root\2026\Trips\2026_Trips_pic.png"));
}

#[test]
fn tc_32_template_batch_index_count() {
    let out = OutputPathTemplateEngine::resolve("(p)(f)_(n:i)_of_(n:c).(o)", Path::new(r"C:\X\a.png"), "pdf", 3, 10);
    assert_eq!(out, PathBuf::from(r"C:\X\a_3_of_10.pdf"));
}

#[test]
fn tc_33_template_date_token() {
    let out = OutputPathTemplateEngine::resolve("(p)(d:yyyyMMdd)_(f).(o)", Path::new(r"C:\X\doc.pdf"), "pdf", 1, 1);
    let fname = out.file_name().unwrap().to_string_lossy();
    assert_eq!(fname.len(), 8 + 1 + 3 + 4);
    assert!(fname.chars().take(8).all(|c| c.is_ascii_digit()));
}

#[test]
fn tc_34_template_collision_safe_unique() {
    let dir = tempfile::tempdir().unwrap();
    let f0 = dir.path().join("dup.png");
    let f1 = dir.path().join("dup (1).png");
    std::fs::write(&f0, b"a").unwrap();
    std::fs::write(&f1, b"b").unwrap();
    let u = OutputPathTemplateEngine::ensure_unique(&f0, &f0);
    assert_eq!(u, dir.path().join("dup (2).png"));
}

// ==================== GROUP 5: RADIAL WHEEL & LIVE SYNC (TC-35..TC-40) ====================

#[test]
fn tc_35_donut_hit_test_cardinal_slices() {
    assert_eq!(DonutGeometry::hit_test(0.0, -100.0, 50.0, 150.0, 8), Some(0));
    assert_eq!(DonutGeometry::hit_test(100.0, 0.0, 50.0, 150.0, 8), Some(2));
    assert_eq!(DonutGeometry::hit_test(0.0, 100.0, 50.0, 150.0, 8), Some(4));
    assert_eq!(DonutGeometry::hit_test(-100.0, 0.0, 50.0, 150.0, 8), Some(6));
}

#[test]
fn tc_36_donut_hit_test_hub_and_outside_none() {
    assert_eq!(DonutGeometry::hit_test(0.0, 0.0, 50.0, 150.0, 8), None);
    assert_eq!(DonutGeometry::hit_test(200.0, 0.0, 50.0, 150.0, 8), None);
}

#[test]
fn tc_37_category_detection_including_rare_formats() {
    assert_eq!(category_for_extension("psd"), FileCategory::Image);
    assert_eq!(category_for_extension("cr2"), FileCategory::Image);
    assert_eq!(category_for_extension("heic"), FileCategory::Image);
    assert_eq!(category_for_extension("exr"), FileCategory::Image);
    assert_eq!(DonutProfileSelector::dominant_category(&["a.pdf", "b.pdf", "c.png"]), FileCategory::Document);
    assert_eq!(DonutProfileSelector::dominant_category(&["a.mp4", "b.mkv"]), FileCategory::Video);
    assert_eq!(DonutProfileSelector::dominant_category(&["a.flac"]), FileCategory::Audio);
}

#[test]
fn tc_38_radial_wheel_default_structure() {
    let cfg = RadialWheelConfig::default();
    for cat in [FileCategory::Image, FileCategory::Document, FileCategory::Video, FileCategory::Audio] {
        let faces = cfg.faces_for(cat);
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].slices.len(), 8);
        assert_eq!(faces[1].slices.len(), 8);
    }
}

#[test]
fn tc_39_radial_wheel_add_delete_reset_face() {
    let mut cfg = RadialWheelConfig::default();
    cfg.faces_for_mut(FileCategory::Image).push(DonutFace::default());
    assert_eq!(cfg.faces_for(FileCategory::Image).len(), 3);
    cfg.faces_for_mut(FileCategory::Image).remove(2);
    assert_eq!(cfg.faces_for(FileCategory::Image).len(), 2);
    cfg.faces_for_mut(FileCategory::Image)[0].title = "Modified".into();
    cfg.reset_category(FileCategory::Image);
    assert_ne!(cfg.faces_for(FileCategory::Image)[0].title, "Modified");
}

#[test]
fn tc_40_radial_wheel_two_way_live_sync_and_unlink() {
    let mut presets = default_presets();
    let mut wheel = RadialWheelConfig::default();
    let pid = presets[1].id.clone();
    wheel.image_faces[0].slices[3].linked_preset_id = Some(pid.clone());

    // Preset Studio -> Radial Wheel
    presets[1].quality = 55;
    wheel.sync_from_presets(&presets);
    assert_eq!(wheel.image_faces[0].slices[3].preset.quality, 55);

    // Radial Wheel -> Preset Studio
    wheel.image_faces[0].slices[3].preset.quality = 77;
    RadialWheelConfig::sync_slice_to_presets(&wheel.image_faces[0].slices[3], &mut presets);
    assert_eq!(presets[1].quality, 77);

    // Graceful unlink when preset is deleted
    presets.retain(|p| p.id != pid);
    wheel.sync_from_presets(&presets);
    assert!(wheel.image_faces[0].slices[3].linked_preset_id.is_none());
}

// ==================== GROUP 6: SETTINGS, STAR LOCK & QUEUE (TC-41..TC-46) ====================

#[test]
fn tc_41_preset_export_import_json_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let json_path = dir.path().join("presets.json");
    let orig = default_presets();
    SettingsStore::export_presets(&orig, &json_path).unwrap();
    let loaded = SettingsStore::import_presets(&json_path).unwrap();
    assert_eq!(orig.len(), loaded.len());
    assert_eq!(orig[0].full_name, loaded[0].full_name);
}

#[test]
fn tc_42_preset_star_protection_serialization() {
    let mut p = ConversionPreset::default();
    assert!(!p.is_starred);
    p.is_starred = true;
    let s = serde_json::to_string(&p).unwrap();
    let back: ConversionPreset = serde_json::from_str(&s).unwrap();
    assert!(back.is_starred);
}

#[test]
fn tc_43_queue_parallel_batch_conversion() {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<PathBuf> = (0..4).map(|i| make_noisy_png(dir.path(), &format!("b{i}.png"), 96, 96)).collect();
    let mgr = ConversionManager::new();
    let preset = ConversionPreset { output_type: OutputType::Jpg, quality: 80, ..Default::default() };
    let settings = AppSettings { max_parallel_jobs: 4, ..Default::default() };
    mgr.enqueue_batch(files, preset, settings);

    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        let snap = mgr.snapshot_jobs();
        if snap.len() == 4 && snap.iter().all(|j| j.status == JobStatus::Completed) {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let snap = mgr.snapshot_jobs();
    assert_eq!(snap.len(), 4);
    assert!(snap.iter().all(|j| j.status == JobStatus::Completed && j.output_path.is_file()));
}

#[test]
fn tc_44_queue_multi_select_remove_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<PathBuf> = (0..3).map(|i| make_noisy_png(dir.path(), &format!("m{i}.png"), 40, 40)).collect();
    let mgr = ConversionManager::new();
    mgr.enqueue_batch(files, ConversionPreset { output_type: OutputType::Bmp, ..Default::default() }, AppSettings::default());
    std::thread::sleep(Duration::from_millis(500));

    let snap = mgr.snapshot_jobs();
    let mut to_remove = HashSet::new();
    to_remove.insert(snap[0].id.clone());
    to_remove.insert(snap[2].id.clone());
    mgr.remove_jobs(&to_remove);

    let after = mgr.snapshot_jobs();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].id, snap[1].id);
}

#[test]
fn tc_45_queue_single_remove_and_clear_finished() {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<PathBuf> = (0..2).map(|i| make_noisy_png(dir.path(), &format!("s{i}.png"), 40, 40)).collect();
    let mgr = ConversionManager::new();
    mgr.enqueue_batch(files, ConversionPreset { output_type: OutputType::Bmp, ..Default::default() }, AppSettings::default());
    std::thread::sleep(Duration::from_millis(500));

    let snap = mgr.snapshot_jobs();
    mgr.remove_job(&snap[0].id);
    assert_eq!(mgr.snapshot_jobs().len(), 1);
    mgr.clear_finished();
    assert_eq!(mgr.snapshot_jobs().len(), 0);
}

#[test]
fn tc_46_post_action_move_to_archive_folder() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_noisy_png(dir.path(), "archive_me.png", 32, 32);
    WindowsIntegration::apply_post_action(&src, InputPostConversionAction::MoveInArchiveFolder).unwrap();
    assert!(!src.exists());
    assert!(dir.path().join("Conversion Archives").join("archive_me.png").is_file());
}

// ==================== GROUP 7: LOCALIZATION & UI RULES (TC-47..TC-48) ====================

const ALL_I18N_KEYS: &[&str] = &[
    "app.title", "app.subtitle", "nav.convert", "nav.wheel", "nav.settings", "nav.diagnostics", "nav.help",
    "btn.add_files", "btn.select_all", "btn.deselect_all", "btn.delete_selected", "btn.remove_item",
    "btn.cancel_all", "btn.open_folder", "btn.retry", "btn.save", "btn.new_preset", "btn.duplicate",
    "btn.delete", "btn.star", "btn.unstar", "btn.import", "btn.export", "btn.install_ctx", "btn.uninstall_ctx",
    "btn.download_ffmpeg", "btn.light_mode", "btn.dark_mode", "label.target_preset", "label.pdf_bar_title",
    "label.queue_title", "settings.tab_general", "settings.tab_presets", "settings.tab_wheel",
    "settings.start_windows", "settings.ctrl_drag", "wheel.add_face", "wheel.delete_face", "wheel.add_slice",
    "msg.saved", "msg.preset_starred_locked", "msg.ffmpeg_downloading", "msg.ffmpeg_extracting",
    "help.shortcuts", "help.templates", "help.sc.open", "help.sc.ctrl_drag", "help.tpl.p", "help.tpl.date",
];

#[test]
fn tc_47_i18n_complete_vi_en_key_parity() {
    for &k in ALL_I18N_KEYS {
        let vi = tr(Lang::Vi, k);
        let en = tr(Lang::En, k);
        assert_ne!(vi, "???", "Missing VI translation for {k}");
        assert_ne!(en, "???", "Missing EN translation for {k}");
    }
}

#[test]
fn tc_48_i18n_zero_emoji_compliance() {
    for &k in ALL_I18N_KEYS {
        for text in [tr(Lang::Vi, k), tr(Lang::En, k)] {
            assert!(!text.chars().any(|c| (c as u32) >= 0x1F300), "Emoji found in key {k}: {text}");
        }
    }
}
