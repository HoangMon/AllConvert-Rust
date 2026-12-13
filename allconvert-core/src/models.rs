use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileCategory {
    Image,
    Document,
    Audio,
    Video,
}

impl FileCategory {
    pub fn badge_label(&self) -> &'static str {
        match self {
            FileCategory::Image => "IMG",
            FileCategory::Document => "PDF",
            FileCategory::Audio => "AUD",
            FileCategory::Video => "VID",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OutputType {
    // Images
    Png,
    Jpg,
    Webp,
    Bmp,
    Tiff,
    Gif,
    Ico,
    // Document
    Pdf,
    // Audio
    Mp3,
    Flac,
    Wav,
    Aac,
    Ogg,
    Opus,
    M4a,
    // Video
    Mp4,
    Mkv,
    Webm,
    Avi,
}

impl OutputType {
    pub const ALL: &'static [OutputType] = &[
        OutputType::Png,
        OutputType::Jpg,
        OutputType::Webp,
        OutputType::Bmp,
        OutputType::Tiff,
        OutputType::Gif,
        OutputType::Ico,
        OutputType::Pdf,
        OutputType::Mp3,
        OutputType::Flac,
        OutputType::Wav,
        OutputType::Aac,
        OutputType::Ogg,
        OutputType::Opus,
        OutputType::M4a,
        OutputType::Mp4,
        OutputType::Mkv,
        OutputType::Webm,
        OutputType::Avi,
    ];

    pub fn extension(&self) -> &'static str {
        match self {
            OutputType::Png => "png",
            OutputType::Jpg => "jpg",
            OutputType::Webp => "webp",
            OutputType::Bmp => "bmp",
            OutputType::Tiff => "tiff",
            OutputType::Gif => "gif",
            OutputType::Ico => "ico",
            OutputType::Pdf => "pdf",
            OutputType::Mp3 => "mp3",
            OutputType::Flac => "flac",
            OutputType::Wav => "wav",
            OutputType::Aac => "aac",
            OutputType::Ogg => "ogg",
            OutputType::Opus => "opus",
            OutputType::M4a => "m4a",
            OutputType::Mp4 => "mp4",
            OutputType::Mkv => "mkv",
            OutputType::Webm => "webm",
            OutputType::Avi => "avi",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            OutputType::Png => "PNG",
            OutputType::Jpg => "JPG",
            OutputType::Webp => "WEBP",
            OutputType::Bmp => "BMP",
            OutputType::Tiff => "TIFF",
            OutputType::Gif => "GIF",
            OutputType::Ico => "ICO",
            OutputType::Pdf => "PDF",
            OutputType::Mp3 => "MP3",
            OutputType::Flac => "FLAC",
            OutputType::Wav => "WAV",
            OutputType::Aac => "AAC",
            OutputType::Ogg => "OGG",
            OutputType::Opus => "OPUS",
            OutputType::M4a => "M4A",
            OutputType::Mp4 => "MP4",
            OutputType::Mkv => "MKV",
            OutputType::Webm => "WEBM",
            OutputType::Avi => "AVI",
        }
    }

    pub fn category(&self) -> FileCategory {
        match self {
            OutputType::Png
            | OutputType::Jpg
            | OutputType::Webp
            | OutputType::Bmp
            | OutputType::Tiff
            | OutputType::Gif
            | OutputType::Ico => FileCategory::Image,
            OutputType::Pdf => FileCategory::Document,
            OutputType::Mp3
            | OutputType::Flac
            | OutputType::Wav
            | OutputType::Aac
            | OutputType::Ogg
            | OutputType::Opus
            | OutputType::M4a => FileCategory::Audio,
            OutputType::Mp4 | OutputType::Mkv | OutputType::Webm | OutputType::Avi => {
                FileCategory::Video
            }
        }
    }

    pub fn from_ext(ext: &str) -> Option<OutputType> {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "png" => Some(OutputType::Png),
            "jpg" | "jpeg" => Some(OutputType::Jpg),
            "webp" => Some(OutputType::Webp),
            "bmp" => Some(OutputType::Bmp),
            "tif" | "tiff" => Some(OutputType::Tiff),
            "gif" => Some(OutputType::Gif),
            "ico" => Some(OutputType::Ico),
            "pdf" => Some(OutputType::Pdf),
            "mp3" => Some(OutputType::Mp3),
            "flac" => Some(OutputType::Flac),
            "wav" => Some(OutputType::Wav),
            "aac" => Some(OutputType::Aac),
            "ogg" => Some(OutputType::Ogg),
            "opus" => Some(OutputType::Opus),
            "m4a" => Some(OutputType::M4a),
            "mp4" => Some(OutputType::Mp4),
            "mkv" => Some(OutputType::Mkv),
            "webm" => Some(OutputType::Webm),
            "avi" => Some(OutputType::Avi),
            _ => None,
        }
    }
}

pub fn category_for_extension(ext: &str) -> FileCategory {
    match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" | "gif" | "ico" | "avif"
        | "heic" | "heif" | "svg" | "psd" | "dng" | "cr2" | "nef" | "arw" | "orf" | "rw2"
        | "pef" | "raf" | "srw" | "tga" | "qoi" | "exr" | "hdr" | "ppm" | "pgm" | "pbm" => {
            FileCategory::Image
        }
        "pdf" | "txt" | "md" | "markdown" | "log" | "csv" | "json" | "xml" => {
            FileCategory::Document
        }
        "mp3" | "flac" | "wav" | "aac" | "ogg" | "opus" | "m4a" | "wma" | "aiff" => {
            FileCategory::Audio
        }
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "wmv" | "flv" | "m4v" | "ts" => {
            FileCategory::Video
        }
        _ => FileCategory::Document,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfPageSizeMode {
    Original,
    A4,
    A5,
    A3,
    Letter,
    Legal,
    CustomMm,
    ScalePercent,
}

impl PdfPageSizeMode {
    pub const ALL: &'static [PdfPageSizeMode] = &[
        PdfPageSizeMode::Original,
        PdfPageSizeMode::A4,
        PdfPageSizeMode::A5,
        PdfPageSizeMode::A3,
        PdfPageSizeMode::Letter,
        PdfPageSizeMode::Legal,
        PdfPageSizeMode::CustomMm,
        PdfPageSizeMode::ScalePercent,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfPageOrientation {
    Auto,
    Portrait,
    Landscape,
}

impl PdfPageOrientation {
    pub const ALL: &'static [PdfPageOrientation] = &[
        PdfPageOrientation::Auto,
        PdfPageOrientation::Portrait,
        PdfPageOrientation::Landscape,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfFitMode {
    Contain,
    Cover,
    Stretch,
}

impl PdfFitMode {
    pub const ALL: &'static [PdfFitMode] = &[
        PdfFitMode::Contain,
        PdfFitMode::Cover,
        PdfFitMode::Stretch,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardwareAccelerationMode {
    Auto,
    None,
    Nvenc,
    Amf,
    Qsv,
}

impl HardwareAccelerationMode {
    pub const ALL: &'static [HardwareAccelerationMode] = &[
        HardwareAccelerationMode::Auto,
        HardwareAccelerationMode::None,
        HardwareAccelerationMode::Nvenc,
        HardwareAccelerationMode::Amf,
        HardwareAccelerationMode::Qsv,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputPostConversionAction {
    None,
    MoveInArchiveFolder,
    MoveToRecycleBin,
    Delete,
}

impl InputPostConversionAction {
    pub const ALL: &'static [InputPostConversionAction] = &[
        InputPostConversionAction::None,
        InputPostConversionAction::MoveInArchiveFolder,
        InputPostConversionAction::MoveToRecycleBin,
        InputPostConversionAction::Delete,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ConversionPreset {
    pub id: String,
    pub full_name: String,
    pub is_starred: bool,
    pub output_type: OutputType,
    pub input_types: Vec<String>,
    pub output_file_name_template: String,
    pub input_post_conversion_action: InputPostConversionAction,
    // Image / Video shared
    pub quality: u8,         // 1..=100
    pub scale_percent: f32,  // 10.0..=400.0
    pub rotation_degrees: i32, // 0, 90, 180, 270
    // PDF Resize & Compress
    pub pdf_page_size_mode: PdfPageSizeMode,
    pub pdf_orientation: PdfPageOrientation,
    pub pdf_fit_mode: PdfFitMode,
    pub pdf_custom_width_mm: f32,
    pub pdf_custom_height_mm: f32,
    pub pdf_scale_percent: f32,
    pub pdf_margin_mm: f32,
    pub pdf_compress_images: bool,
    pub pdf_image_quality: u8,
    pub pdf_target_dpi: u32,
    // Audio / Video
    pub audio_bitrate_kbps: u32,
    pub audio_speed: f32,
    pub audio_pitch_semitones: f32,
    pub video_crf: u8,
    pub video_fps: u32,
    pub enable_audio: bool,
    pub custom_ffmpeg_args: String,
}

impl Default for ConversionPreset {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            full_name: "To Png".to_string(),
            is_starred: false,
            output_type: OutputType::Png,
            input_types: vec![
                "jpg".into(),
                "jpeg".into(),
                "webp".into(),
                "bmp".into(),
                "tiff".into(),
                "gif".into(),
                "ico".into(),
                "pdf".into(),
            ],
            output_file_name_template: "(p)(f).(o)".to_string(),
            input_post_conversion_action: InputPostConversionAction::None,
            quality: 85,
            scale_percent: 100.0,
            rotation_degrees: 0,
            pdf_page_size_mode: PdfPageSizeMode::Original,
            pdf_orientation: PdfPageOrientation::Auto,
            pdf_fit_mode: PdfFitMode::Contain,
            pdf_custom_width_mm: 210.0,
            pdf_custom_height_mm: 297.0,
            pdf_scale_percent: 100.0,
            pdf_margin_mm: 0.0,
            pdf_compress_images: false,
            pdf_image_quality: 75,
            pdf_target_dpi: 150,
            audio_bitrate_kbps: 192,
            audio_speed: 1.0,
            audio_pitch_semitones: 0.0,
            video_crf: 23,
            video_fps: 0,
            enable_audio: true,
            custom_ffmpeg_args: String::new(),
        }
    }
}

impl ConversionPreset {
    pub fn short_name(&self) -> &str {
        self.full_name
            .rsplit('/')
            .next()
            .unwrap_or(&self.full_name)
    }

    pub fn supports_extension(&self, ext: &str) -> bool {
        if self.input_types.is_empty() {
            return true;
        }
        let clean = ext.trim_start_matches('.').to_ascii_lowercase();
        self.input_types.iter().any(|t| t.eq_ignore_ascii_case(&clean))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: String, // "vi-VN" | "en-US"
    pub dark_mode: bool,
    pub max_parallel_jobs: usize,
    pub hardware_acceleration: HardwareAccelerationMode,
    pub default_post_action: InputPostConversionAction,
    pub auto_close_after_conversion: bool,
    pub auto_close_delay_secs: u32,
    pub start_with_windows: bool,
    pub start_minimized_to_tray: bool,
    pub enable_ctrl_drag_wheel: bool,
    pub auto_check_updates: bool,
    pub auto_download_ffmpeg: bool,
    pub auto_download_pdfium: bool,
    pub custom_ffmpeg_path: String,
    pub custom_pdfium_path: String,
    pub presets: Vec<ConversionPreset>,
    pub radial_wheel: crate::donut::RadialWheelConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        Self {
            language: "vi-VN".to_string(),
            dark_mode: false,
            max_parallel_jobs: (cores / 2).clamp(2, 8),
            hardware_acceleration: HardwareAccelerationMode::Auto,
            default_post_action: InputPostConversionAction::None,
            auto_close_after_conversion: false,
            auto_close_delay_secs: 3,
            start_with_windows: false,
            start_minimized_to_tray: true,
            enable_ctrl_drag_wheel: true,
            auto_check_updates: true,
            auto_download_ffmpeg: true,
            auto_download_pdfium: false,
            custom_ffmpeg_path: String::new(),
            custom_pdfium_path: String::new(),
            presets: default_presets(),
            radial_wheel: crate::donut::RadialWheelConfig::default(),
        }
    }
}

pub fn default_presets() -> Vec<ConversionPreset> {
    let img_inputs: Vec<String> = vec![
        "png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff", "gif", "ico", "pdf", "psd", "heic",
        "heif", "avif", "dng", "cr2", "nef", "arw", "orf", "rw2", "pef", "raf", "srw", "tga",
        "qoi", "exr", "hdr",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let video_inputs: Vec<String> = vec![
        "mp4", "mkv", "webm", "avi", "mov", "wmv", "flv", "m4v", "gif",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    let audio_inputs: Vec<String> = vec![
        "mp3", "flac", "wav", "aac", "ogg", "opus", "m4a", "wma", "mp4", "mkv", "webm", "avi",
        "mov",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    vec![
        ConversionPreset {
            full_name: "To Png".into(),
            output_type: OutputType::Png,
            input_types: img_inputs.clone(),
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Jpg".into(),
            output_type: OutputType::Jpg,
            input_types: img_inputs.clone(),
            quality: 88,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Webp".into(),
            output_type: OutputType::Webp,
            input_types: img_inputs.clone(),
            quality: 85,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Ico".into(),
            output_type: OutputType::Ico,
            input_types: img_inputs.clone(),
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Pdf".into(),
            output_type: OutputType::Pdf,
            input_types: vec![
                "png", "jpg", "jpeg", "webp", "bmp", "tiff", "gif", "txt", "md", "pdf",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            pdf_page_size_mode: PdfPageSizeMode::A4,
            pdf_margin_mm: 8.0,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "PDF Tools/PDF Resize to A4".into(),
            output_type: OutputType::Pdf,
            input_types: vec!["pdf".into()],
            output_file_name_template: "(p)(f)_A4.(o)".into(),
            pdf_page_size_mode: PdfPageSizeMode::A4,
            pdf_orientation: PdfPageOrientation::Auto,
            pdf_fit_mode: PdfFitMode::Contain,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "PDF Tools/PDF Resize to A5".into(),
            output_type: OutputType::Pdf,
            input_types: vec!["pdf".into()],
            output_file_name_template: "(p)(f)_A5.(o)".into(),
            pdf_page_size_mode: PdfPageSizeMode::A5,
            pdf_orientation: PdfPageOrientation::Auto,
            pdf_fit_mode: PdfFitMode::Contain,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "PDF Tools/PDF Scale 50%".into(),
            output_type: OutputType::Pdf,
            input_types: vec!["pdf".into()],
            output_file_name_template: "(p)(f)_50pct.(o)".into(),
            pdf_page_size_mode: PdfPageSizeMode::ScalePercent,
            pdf_scale_percent: 50.0,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "PDF Tools/PDF Compress".into(),
            output_type: OutputType::Pdf,
            input_types: vec!["pdf".into()],
            output_file_name_template: "(p)(f)_compressed.(o)".into(),
            pdf_page_size_mode: PdfPageSizeMode::Original,
            pdf_compress_images: true,
            pdf_image_quality: 60,
            pdf_target_dpi: 120,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "Image Resize/Jpg Scale 50%".into(),
            output_type: OutputType::Jpg,
            input_types: img_inputs.clone(),
            output_file_name_template: "(p)(f)_50pct.(o)".into(),
            scale_percent: 50.0,
            quality: 82,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "Image Resize/Png Scale 50%".into(),
            output_type: OutputType::Png,
            input_types: img_inputs.clone(),
            output_file_name_template: "(p)(f)_50pct.(o)".into(),
            scale_percent: 50.0,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Mp4".into(),
            output_type: OutputType::Mp4,
            input_types: video_inputs.clone(),
            video_crf: 23,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Gif".into(),
            output_type: OutputType::Gif,
            input_types: video_inputs.clone(),
            video_fps: 15,
            scale_percent: 75.0,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "Video Tools/Mp4 Scale 50%".into(),
            output_type: OutputType::Mp4,
            input_types: video_inputs,
            output_file_name_template: "(p)(f)_50pct.(o)".into(),
            scale_percent: 50.0,
            video_crf: 24,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Mp3".into(),
            output_type: OutputType::Mp3,
            input_types: audio_inputs.clone(),
            audio_bitrate_kbps: 192,
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Wav".into(),
            output_type: OutputType::Wav,
            input_types: audio_inputs.clone(),
            ..Default::default()
        },
        ConversionPreset {
            full_name: "To Flac".into(),
            output_type: OutputType::Flac,
            input_types: audio_inputs,
            ..Default::default()
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Canceled,
}

#[derive(Debug, Clone)]
pub struct ConversionJob {
    pub id: String,
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub preset: ConversionPreset,
    pub status: JobStatus,
    pub progress: f32, // 0.0..=1.0
    pub status_message: String,
    pub error_message: Option<String>,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub elapsed_ms: u64,
}

impl ConversionJob {
    pub fn new(input_path: PathBuf, output_path: PathBuf, preset: ConversionPreset) -> Self {
        let input_bytes = std::fs::metadata(&input_path).map(|m| m.len()).unwrap_or(0);
        Self {
            id: Uuid::new_v4().to_string(),
            input_path,
            output_path,
            preset,
            status: JobStatus::Queued,
            progress: 0.0,
            status_message: String::new(),
            error_message: None,
            input_bytes,
            output_bytes: 0,
            elapsed_ms: 0,
        }
    }
}
