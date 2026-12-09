use crate::models::{
    category_for_extension, ConversionPreset, FileCategory, OutputType, PdfFitMode,
    PdfPageOrientation, PdfPageSizeMode,
};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DonutSlice {
    pub label: String,
    pub subtitle: String,
    pub output_type: OutputType,
    pub linked_preset_id: Option<String>,
    pub preset: ConversionPreset,
}

impl Default for DonutSlice {
    fn default() -> Self {
        Self {
            label: "PNG".to_string(),
            subtitle: String::new(),
            output_type: OutputType::Png,
            linked_preset_id: None,
            preset: ConversionPreset::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DonutFace {
    pub title: String,
    pub slices: Vec<DonutSlice>,
}

impl Default for DonutFace {
    fn default() -> Self {
        Self {
            title: "Custom Face".to_string(),
            slices: vec![
                DonutSlice::default(),
                DonutSlice {
                    label: "JPG".to_string(),
                    subtitle: "85%".to_string(),
                    output_type: OutputType::Jpg,
                    linked_preset_id: None,
                    preset: ConversionPreset {
                        full_name: "Quick JPG".to_string(),
                        output_type: OutputType::Jpg,
                        quality: 85,
                        ..Default::default()
                    },
                },
                DonutSlice {
                    label: "WEBP".to_string(),
                    subtitle: "85%".to_string(),
                    output_type: OutputType::Webp,
                    linked_preset_id: None,
                    preset: ConversionPreset {
                        full_name: "Quick WEBP".to_string(),
                        output_type: OutputType::Webp,
                        quality: 85,
                        ..Default::default()
                    },
                },
                DonutSlice {
                    label: "PDF".to_string(),
                    subtitle: "A4".to_string(),
                    output_type: OutputType::Pdf,
                    linked_preset_id: None,
                    preset: ConversionPreset {
                        full_name: "Quick PDF".to_string(),
                        output_type: OutputType::Pdf,
                        pdf_page_size_mode: PdfPageSizeMode::A4,
                        ..Default::default()
                    },
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RadialWheelConfig {
    pub image_faces: Vec<DonutFace>,
    pub document_faces: Vec<DonutFace>,
    pub video_faces: Vec<DonutFace>,
    pub audio_faces: Vec<DonutFace>,
}

impl Default for RadialWheelConfig {
    fn default() -> Self {
        Self {
            image_faces: DonutProfileSelector::build_faces(FileCategory::Image).to_vec(),
            document_faces: DonutProfileSelector::build_faces(FileCategory::Document).to_vec(),
            video_faces: DonutProfileSelector::build_faces(FileCategory::Video).to_vec(),
            audio_faces: DonutProfileSelector::build_faces(FileCategory::Audio).to_vec(),
        }
    }
}

impl RadialWheelConfig {
    pub fn faces_for(&self, cat: FileCategory) -> &[DonutFace] {
        match cat {
            FileCategory::Image => &self.image_faces,
            FileCategory::Document => &self.document_faces,
            FileCategory::Video => &self.video_faces,
            FileCategory::Audio => &self.audio_faces,
        }
    }

    pub fn faces_for_mut(&mut self, cat: FileCategory) -> &mut Vec<DonutFace> {
        match cat {
            FileCategory::Image => &mut self.image_faces,
            FileCategory::Document => &mut self.document_faces,
            FileCategory::Video => &mut self.video_faces,
            FileCategory::Audio => &mut self.audio_faces,
        }
    }

    pub fn reset_category(&mut self, cat: FileCategory) {
        *self.faces_for_mut(cat) = DonutProfileSelector::build_faces(cat).to_vec();
    }

    /// Continuously synchronizes all linked Radial Wheel slices from the latest Preset Studio definitions.
    /// Also matches by `full_name` fallback if an older config wasn't linked by ID yet.
    pub fn sync_from_presets(&mut self, presets: &[ConversionPreset]) {
        for faces in [
            &mut self.image_faces,
            &mut self.document_faces,
            &mut self.video_faces,
            &mut self.audio_faces,
        ] {
            for face in faces.iter_mut() {
                for slice in face.slices.iter_mut() {
                    if let Some(ref pid) = slice.linked_preset_id.clone() {
                        if let Some(p) = presets.iter().find(|p| p.id == *pid) {
                            slice.output_type = p.output_type;
                            slice.preset = p.clone();
                        } else {
                            // Linked preset was removed; keep slice standalone with its last settings
                            slice.linked_preset_id = None;
                        }
                    } else if let Some(p) = presets
                        .iter()
                        .find(|p| p.full_name.eq_ignore_ascii_case(&slice.preset.full_name))
                    {
                        slice.linked_preset_id = Some(p.id.clone());
                        slice.output_type = p.output_type;
                        slice.preset = p.clone();
                    }
                }
            }
        }
    }

    /// Pushes edits made on a linked Radial Wheel slice immediately back to its Preset Studio entry.
    pub fn sync_slice_to_presets(slice: &DonutSlice, presets: &mut [ConversionPreset]) {
        if let Some(ref pid) = slice.linked_preset_id {
            if let Some(p) = presets.iter_mut().find(|p| p.id == *pid) {
                p.output_type = slice.output_type;
                p.quality = slice.preset.quality;
                p.scale_percent = slice.preset.scale_percent;
                p.pdf_page_size_mode = slice.preset.pdf_page_size_mode;
                p.pdf_compress_images = slice.preset.pdf_compress_images;
                p.audio_bitrate_kbps = slice.preset.audio_bitrate_kbps;
                p.video_crf = slice.preset.video_crf;
            }
        }
    }
}

/// Pure geometry math for the KnifeLemon/Filee-inspired radial donut wheel.
pub struct DonutGeometry;

impl DonutGeometry {
    /// Returns the hovered slice index `0..slice_count` if `(dx, dy)` lies inside `[inner_r, outer_r]`.
    /// Slice 0 is centered at 12 o'clock (`-PI / 2`), proceeding clockwise.
    pub fn hit_test(dx: f32, dy: f32, inner_r: f32, outer_r: f32, slice_count: usize) -> Option<usize> {
        if slice_count == 0 {
            return None;
        }
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < inner_r || dist > outer_r {
            return None;
        }

        let step = 2.0 * PI / slice_count as f32;
        // Shift angle so 0 starts at top-left edge of slice 0 (-PI/2 - step/2)
        let mut angle = dy.atan2(dx) + PI / 2.0 + step / 2.0;
        while angle < 0.0 {
            angle += 2.0 * PI;
        }
        while angle >= 2.0 * PI {
            angle -= 2.0 * PI;
        }

        let idx = (angle / step).floor() as usize;
        Some(idx.min(slice_count - 1))
    }

    /// Returns `(start_angle, end_angle)` in radians for slice `index` (clockwise from 12 o'clock center).
    pub fn slice_angles(index: usize, slice_count: usize) -> (f32, f32) {
        let step = 2.0 * PI / slice_count.max(1) as f32;
        let center = -PI / 2.0 + index as f32 * step;
        (center - step / 2.0, center + step / 2.0)
    }

    /// Computes radial pop-out unit vector `(ux, uy)` for a slice center.
    pub fn slice_center_dir(index: usize, slice_count: usize) -> (f32, f32) {
        let (a0, a1) = Self::slice_angles(index, slice_count);
        let mid = (a0 + a1) * 0.5;
        (mid.cos(), mid.sin())
    }
}

pub struct DonutProfileSelector;

impl DonutProfileSelector {
    pub fn dominant_category(paths: &[impl AsRef<Path>]) -> FileCategory {
        let mut img = 0usize;
        let mut doc = 0usize;
        let mut vid = 0usize;
        let mut aud = 0usize;
        for p in paths {
            let ext = p
                .as_ref()
                .extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default();
            match category_for_extension(&ext) {
                FileCategory::Image => img += 1,
                FileCategory::Document => doc += 1,
                FileCategory::Video => vid += 1,
                FileCategory::Audio => aud += 1,
            }
        }
        let max_val = img.max(doc).max(vid).max(aud);
        if max_val == 0 || img == max_val {
            FileCategory::Image
        } else if doc == max_val {
            FileCategory::Document
        } else if vid == max_val {
            FileCategory::Video
        } else {
            FileCategory::Audio
        }
    }

    /// Returns 2 faces (Primary 8 slices + Secondary tools/formats) for the detected category.
    pub fn build_faces(category: FileCategory) -> [DonutFace; 2] {
        match category {
            FileCategory::Image => [
                DonutFace {
                    title: "Quick Image Formats".to_string(),
                    slices: vec![
                        Self::slice("PNG", "", OutputType::Png, 90, 100.0),
                        Self::slice("WEBP", "85%", OutputType::Webp, 85, 100.0),
                        Self::slice("PDF", "A4", OutputType::Pdf, 85, 100.0),
                        Self::slice("JPG", "70%", OutputType::Jpg, 70, 100.0),
                        Self::slice("ICO", "Multi", OutputType::Ico, 90, 100.0),
                        Self::slice("BMP", "", OutputType::Bmp, 100, 100.0),
                        Self::slice("TIFF", "", OutputType::Tiff, 95, 100.0),
                        Self::slice("GIF", "", OutputType::Gif, 85, 100.0),
                    ],
                },
                DonutFace {
                    title: "Image Resize & Optimize".to_string(),
                    slices: vec![
                        Self::slice("PNG", "50%", OutputType::Png, 90, 50.0),
                        Self::slice("JPG", "50%", OutputType::Jpg, 80, 50.0),
                        Self::slice("WEBP", "50%", OutputType::Webp, 80, 50.0),
                        Self::slice("JPG", "95%", OutputType::Jpg, 95, 100.0),
                        Self::slice("PNG", "25%", OutputType::Png, 90, 25.0),
                        Self::slice("JPG", "25%", OutputType::Jpg, 75, 25.0),
                        Self::slice("WEBP", "25%", OutputType::Webp, 75, 25.0),
                        Self::slice("PDF", "Fit", OutputType::Pdf, 85, 100.0),
                    ],
                },
            ],
            FileCategory::Document => [
                DonutFace {
                    title: "PDF Resize & Export".to_string(),
                    slices: vec![
                        Self::pdf_slice("PDF", "A4", PdfPageSizeMode::A4, 100.0, false, 80),
                        Self::pdf_slice("PDF", "A5", PdfPageSizeMode::A5, 100.0, false, 80),
                        Self::pdf_slice("PDF", "50%", PdfPageSizeMode::ScalePercent, 50.0, false, 80),
                        Self::pdf_slice("PDF", "Compress", PdfPageSizeMode::Original, 100.0, true, 60),
                        Self::slice("PNG", "150 DPI", OutputType::Png, 90, 100.0),
                        Self::slice("JPG", "150 DPI", OutputType::Jpg, 85, 100.0),
                        Self::slice("WEBP", "150 DPI", OutputType::Webp, 85, 100.0),
                        Self::pdf_slice("PDF", "Letter", PdfPageSizeMode::Letter, 100.0, false, 80),
                    ],
                },
                DonutFace {
                    title: "Extended PDF Tools".to_string(),
                    slices: vec![
                        Self::pdf_slice("PDF", "A3", PdfPageSizeMode::A3, 100.0, false, 80),
                        Self::pdf_slice("PDF", "75%", PdfPageSizeMode::ScalePercent, 75.0, false, 80),
                        Self::pdf_slice("PDF", "Light", PdfPageSizeMode::Original, 100.0, true, 45),
                        Self::slice("TIFF", "", OutputType::Tiff, 90, 100.0),
                        Self::slice("BMP", "", OutputType::Bmp, 100, 100.0),
                        Self::slice("PNG", "50%", OutputType::Png, 90, 50.0),
                        Self::slice("JPG", "70%", OutputType::Jpg, 70, 100.0),
                        Self::pdf_slice("PDF", "Legal", PdfPageSizeMode::Legal, 100.0, false, 80),
                    ],
                },
            ],
            FileCategory::Video => [
                DonutFace {
                    title: "Video Convert & Audio".to_string(),
                    slices: vec![
                        Self::slice("MP4", "H.264", OutputType::Mp4, 85, 100.0),
                        Self::slice("MKV", "", OutputType::Mkv, 85, 100.0),
                        Self::slice("WEBM", "", OutputType::Webm, 80, 100.0),
                        Self::slice("GIF", "15 FPS", OutputType::Gif, 85, 75.0),
                        Self::slice("MP3", "Audio", OutputType::Mp3, 85, 100.0),
                        Self::slice("WAV", "Audio", OutputType::Wav, 100, 100.0),
                        Self::slice("MP4", "50%", OutputType::Mp4, 80, 50.0),
                        Self::slice("AVI", "", OutputType::Avi, 85, 100.0),
                    ],
                },
                DonutFace {
                    title: "Extended Video & Audio".to_string(),
                    slices: vec![
                        Self::slice("MP4", "25%", OutputType::Mp4, 80, 25.0),
                        Self::slice("AAC", "Audio", OutputType::Aac, 85, 100.0),
                        Self::slice("FLAC", "Audio", OutputType::Flac, 100, 100.0),
                        Self::slice("OPUS", "Audio", OutputType::Opus, 85, 100.0),
                        Self::slice("OGG", "Audio", OutputType::Ogg, 85, 100.0),
                        Self::slice("M4A", "Audio", OutputType::M4a, 85, 100.0),
                        Self::slice("GIF", "50%", OutputType::Gif, 80, 50.0),
                        Self::slice("WEBM", "50%", OutputType::Webm, 80, 50.0),
                    ],
                },
            ],
            FileCategory::Audio => [
                DonutFace {
                    title: "Audio Formats".to_string(),
                    slices: vec![
                        Self::slice("MP3", "192k", OutputType::Mp3, 85, 100.0),
                        Self::slice("WAV", "PCM", OutputType::Wav, 100, 100.0),
                        Self::slice("FLAC", "Lossless", OutputType::Flac, 100, 100.0),
                        Self::slice("AAC", "192k", OutputType::Aac, 85, 100.0),
                        Self::slice("OGG", "", OutputType::Ogg, 85, 100.0),
                        Self::slice("OPUS", "", OutputType::Opus, 85, 100.0),
                        Self::slice("M4A", "", OutputType::M4a, 85, 100.0),
                        Self::audio_speed_slice("MP3", "1.25x", 1.25),
                    ],
                },
                DonutFace {
                    title: "Audio Bitrate & Speed".to_string(),
                    slices: vec![
                        Self::audio_bitrate_slice("MP3", "320k", 320),
                        Self::audio_bitrate_slice("MP3", "128k", 128),
                        Self::audio_speed_slice("MP3", "1.5x", 1.5),
                        Self::audio_speed_slice("MP3", "0.75x", 0.75),
                        Self::slice("FLAC", "", OutputType::Flac, 100, 100.0),
                        Self::slice("WAV", "", OutputType::Wav, 100, 100.0),
                        Self::slice("OPUS", "", OutputType::Opus, 85, 100.0),
                        Self::slice("M4A", "", OutputType::M4a, 85, 100.0),
                    ],
                },
            ],
        }
    }

    fn slice(
        label: &str,
        subtitle: &str,
        output_type: OutputType,
        quality: u8,
        scale_percent: f32,
    ) -> DonutSlice {
        let mut preset = ConversionPreset {
            full_name: if subtitle.is_empty() {
                format!("Quick {label}")
            } else {
                format!("Quick {label} ({subtitle})")
            },
            output_type,
            quality,
            scale_percent,
            ..Default::default()
        };
        if (scale_percent - 100.0).abs() > 0.1 {
            preset.output_file_name_template =
                format!("(p)(f)_{}pct.(o)", scale_percent.round() as i32);
        }
        if output_type == OutputType::Pdf {
            preset.pdf_page_size_mode = if subtitle == "A4" {
                PdfPageSizeMode::A4
            } else {
                PdfPageSizeMode::Original
            };
        }
        DonutSlice {
            label: label.to_string(),
            subtitle: subtitle.to_string(),
            output_type,
            linked_preset_id: None,
            preset,
        }
    }

    fn pdf_slice(
        label: &str,
        subtitle: &str,
        size_mode: PdfPageSizeMode,
        scale_percent: f32,
        compress: bool,
        img_quality: u8,
    ) -> DonutSlice {
        let suffix = subtitle.replace('%', "pct").replace(' ', "_");
        let preset = ConversionPreset {
            full_name: format!("PDF {subtitle}"),
            output_type: OutputType::Pdf,
            output_file_name_template: format!("(p)(f)_{suffix}.(o)"),
            pdf_page_size_mode: size_mode,
            pdf_orientation: PdfPageOrientation::Auto,
            pdf_fit_mode: PdfFitMode::Contain,
            pdf_scale_percent: scale_percent,
            pdf_compress_images: compress,
            pdf_image_quality: img_quality,
            ..Default::default()
        };
        DonutSlice {
            label: label.to_string(),
            subtitle: subtitle.to_string(),
            output_type: OutputType::Pdf,
            linked_preset_id: None,
            preset,
        }
    }

    fn audio_speed_slice(label: &str, subtitle: &str, speed: f32) -> DonutSlice {
        let preset = ConversionPreset {
            full_name: format!("MP3 Speed {subtitle}"),
            output_type: OutputType::Mp3,
            output_file_name_template: format!("(p)(f)_{subtitle}.(o)"),
            audio_speed: speed,
            ..Default::default()
        };
        DonutSlice {
            label: label.to_string(),
            subtitle: subtitle.to_string(),
            output_type: OutputType::Mp3,
            linked_preset_id: None,
            preset,
        }
    }

    fn audio_bitrate_slice(label: &str, subtitle: &str, kbps: u32) -> DonutSlice {
        let preset = ConversionPreset {
            full_name: format!("MP3 {subtitle}"),
            output_type: OutputType::Mp3,
            output_file_name_template: format!("(p)(f)_{subtitle}.(o)"),
            audio_bitrate_kbps: kbps,
            ..Default::default()
        };
        DonutSlice {
            label: label.to_string(),
            subtitle: subtitle.to_string(),
            output_type: OutputType::Mp3,
            linked_preset_id: None,
            preset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_top_and_right_slices() {
        // 12 o'clock (dx=0, dy=-100) -> slice 0
        assert_eq!(DonutGeometry::hit_test(0.0, -100.0, 50.0, 150.0, 8), Some(0));
        // 3 o'clock (dx=100, dy=0) -> slice 2
        assert_eq!(DonutGeometry::hit_test(100.0, 0.0, 50.0, 150.0, 8), Some(2));
        // Inside center hole -> None
        assert_eq!(DonutGeometry::hit_test(10.0, 10.0, 50.0, 150.0, 8), None);
        // Outside outer radius -> None
        assert_eq!(DonutGeometry::hit_test(0.0, -200.0, 50.0, 150.0, 8), None);
    }

    #[test]
    fn builds_eight_slices_for_all_categories() {
        for cat in [
            FileCategory::Image,
            FileCategory::Document,
            FileCategory::Video,
            FileCategory::Audio,
        ] {
            let faces = DonutProfileSelector::build_faces(cat);
            assert_eq!(faces[0].slices.len(), 8);
            assert_eq!(faces[1].slices.len(), 8);
        }
    }

    #[test]
    fn syncs_linked_slice_two_way_with_presets() {
        let mut presets = crate::models::default_presets();
        let mut wheel = RadialWheelConfig::default();
        let target_id = presets[0].id.clone();

        wheel.image_faces[0].slices[0].linked_preset_id = Some(target_id.clone());
        presets[0].quality = 62;
        presets[0].scale_percent = 50.0;

        wheel.sync_from_presets(&presets);
        assert_eq!(wheel.image_faces[0].slices[0].preset.quality, 62);
        assert!((wheel.image_faces[0].slices[0].preset.scale_percent - 50.0).abs() < 0.01);

        // Reverse sync from slice edit back to Preset Studio
        wheel.image_faces[0].slices[0].preset.quality = 91;
        RadialWheelConfig::sync_slice_to_presets(&wheel.image_faces[0].slices[0], &mut presets);
        assert_eq!(presets[0].quality, 91);
    }
}
