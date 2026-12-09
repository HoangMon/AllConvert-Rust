use crate::models::{ConversionPreset, OutputType};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

pub struct ImageEngine;

impl ImageEngine {
    pub fn convert(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        on_progress(0.1);
        let img = image::open(input_path)
            .map_err(|e| format!("Failed to decode image '{}': {e}", input_path.display()))?;
        on_progress(0.35);

        let transformed = Self::apply_transforms(img, preset);
        on_progress(0.65);

        Self::save_image(&transformed, output_path, preset.output_type, preset.quality)?;
        on_progress(1.0);
        Ok(())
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
            OutputType::Webp => img
                .save_with_format(output_path, ImageFormat::WebP)
                .map_err(|e| e.to_string()),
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
            // Pad into square canvas centered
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
    fn converts_png_to_jpg_webp_ico() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("sample.png");
        let img = RgbaImage::from_pixel(128, 96, Rgba([37, 99, 235, 255]));
        img.save(&src).unwrap();

        for (ext, ot) in [
            ("jpg", OutputType::Jpg),
            ("webp", OutputType::Webp),
            ("ico", OutputType::Ico),
        ] {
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
