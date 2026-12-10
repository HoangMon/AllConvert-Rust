use allconvert_core::models::FileCategory;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub surface_bg: Color32,
    pub card_bg: Color32,
    pub subtle_bg: Color32,
    pub border_light: Color32,
    pub border_strong: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_soft: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent_banner_bg: Color32,
    pub accent_banner_border: Color32,
    pub accent_banner_fg: Color32,
    pub success: Color32,
    pub success_soft: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub badge_pdf: Color32,
    pub badge_image: Color32,
    pub badge_video: Color32,
    pub badge_audio: Color32,
    pub donut_slice_bg: Color32,
    pub donut_slice_hover: Color32,
    pub donut_hub_bg: Color32,
}

impl ThemePalette {
    /// Exact tokens from `design-system/allconvert/MASTER.md` (WCAG AA >= 4.5:1).
    pub fn light() -> Self {
        Self {
            surface_bg: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            card_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            subtle_bg: Color32::from_rgb(0xE8, 0xEE, 0xF5),
            border_light: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            border_strong: Color32::from_rgb(0x64, 0x74, 0x8B),
            primary: Color32::from_rgb(0x25, 0x63, 0xEB),
            primary_hover: Color32::from_rgb(0x1D, 0x4E, 0xD8),
            primary_soft: Color32::from_rgb(0xEF, 0xF6, 0xFF),
            text_primary: Color32::from_rgb(0x0F, 0x17, 0x2A),
            text_secondary: Color32::from_rgb(0x33, 0x41, 0x55),
            text_muted: Color32::from_rgb(0x47, 0x55, 0x69),
            accent_banner_bg: Color32::from_rgb(0xFF, 0xF7, 0xED),
            accent_banner_border: Color32::from_rgb(0xFB, 0x92, 0x3C),
            accent_banner_fg: Color32::from_rgb(0x9A, 0x34, 0x12),
            success: Color32::from_rgb(0x04, 0x78, 0x57),
            success_soft: Color32::from_rgb(0xEC, 0xFD, 0xF5),
            danger: Color32::from_rgb(0xDC, 0x26, 0x26),
            danger_soft: Color32::from_rgb(0xFE, 0xF2, 0xF2),
            warning: Color32::from_rgb(0xB4, 0x53, 0x09),
            warning_soft: Color32::from_rgb(0xFF, 0xFB, 0xEB),
            badge_pdf: Color32::from_rgb(0xEA, 0x58, 0x0C),
            badge_image: Color32::from_rgb(0x7C, 0x3A, 0xED),
            badge_video: Color32::from_rgb(0xDB, 0x27, 0x77),
            badge_audio: Color32::from_rgb(0x0D, 0x94, 0x88),
            donut_slice_bg: Color32::from_rgb(0xF6, 0xF5, 0xF3),
            donut_slice_hover: Color32::from_rgb(0x6D, 0x63, 0xE6),
            donut_hub_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        }
    }

    pub fn dark() -> Self {
        Self {
            surface_bg: Color32::from_rgb(0x0F, 0x17, 0x2A),
            card_bg: Color32::from_rgb(0x19, 0x21, 0x34),
            subtle_bg: Color32::from_rgb(0x22, 0x2D, 0x45),
            border_light: Color32::from_rgb(0x2D, 0x3B, 0x55),
            border_strong: Color32::from_rgb(0x47, 0x55, 0x69),
            primary: Color32::from_rgb(0x3B, 0x82, 0xF6),
            primary_hover: Color32::from_rgb(0x25, 0x63, 0xEB),
            primary_soft: Color32::from_rgb(0x1E, 0x3A, 0x5F),
            text_primary: Color32::from_rgb(0xF8, 0xFA, 0xFC),
            text_secondary: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            text_muted: Color32::from_rgb(0x94, 0xA3, 0xB8),
            accent_banner_bg: Color32::from_rgb(0x2C, 0x1D, 0x11),
            accent_banner_border: Color32::from_rgb(0x9A, 0x34, 0x12),
            accent_banner_fg: Color32::from_rgb(0xFD, 0xBA, 0x74),
            success: Color32::from_rgb(0x34, 0xD3, 0x99),
            success_soft: Color32::from_rgb(0x06, 0x4E, 0x3B),
            danger: Color32::from_rgb(0xF8, 0x71, 0x71),
            danger_soft: Color32::from_rgb(0x45, 0x1A, 0x1A),
            warning: Color32::from_rgb(0xFB, 0xBF, 0x24),
            warning_soft: Color32::from_rgb(0x45, 0x2B, 0x09),
            badge_pdf: Color32::from_rgb(0xEA, 0x58, 0x0C),
            badge_image: Color32::from_rgb(0x7C, 0x3A, 0xED),
            badge_video: Color32::from_rgb(0xDB, 0x27, 0x77),
            badge_audio: Color32::from_rgb(0x0D, 0x94, 0x88),
            donut_slice_bg: Color32::from_rgb(0x1E, 0x29, 0x3B),
            donut_slice_hover: Color32::from_rgb(0x63, 0x66, 0xF1),
            donut_hub_bg: Color32::from_rgb(0x0F, 0x17, 0x2A),
        }
    }

    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self::dark()
        } else {
            Self::light()
        }
    }

    pub fn category_badge(&self, cat: FileCategory) -> Color32 {
        match cat {
            FileCategory::Document => self.badge_pdf,
            FileCategory::Image => self.badge_image,
            FileCategory::Video => self.badge_video,
            FileCategory::Audio => self.badge_audio,
        }
    }
}

/// Loads Windows `Segoe UI` and `Consolas` fonts so Vietnamese diacritics render crisply
/// with minimal RAM footprint (no redundant embedded fallback fonts).
pub fn configure_vietnamese_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();

    let ui_font_candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    for path in ui_font_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push("segoe_ui".to_owned());
            break;
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\cour.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("consolas".to_owned(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push("consolas".to_owned());
            break;
        }
    }
    if fonts
        .families
        .get(&FontFamily::Monospace)
        .map(|v| v.is_empty())
        .unwrap_or(true)
    {
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("segoe_ui".to_owned());
    }

    ctx.set_fonts(fonts);
}

/// Applies full WCAG-AA Light or Dark visuals including high-contrast ComboBoxes and popups.
pub fn apply_theme(ctx: &egui::Context, dark: bool) -> ThemePalette {
    let p = ThemePalette::for_mode(dark);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.surface_bg;
    visuals.window_fill = p.card_bg;
    visuals.faint_bg_color = p.subtle_bg;
    visuals.extreme_bg_color = p.card_bg;
    visuals.override_text_color = Some(p.text_primary);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_light);
    visuals.window_corner_radius = CornerRadius::same(10);

    // Ensure buttons, inputs, and ComboBox dropdown items have crisp contrast in BOTH Light & Dark mode
    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.subtle_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_light);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

    // Distinct rail/track fill for Sliders & Checkboxes so tracks are clearly visible on card_bg
    let slider_track_bg = if dark {
        Color32::from_rgb(0x33, 0x41, 0x55)
    } else {
        Color32::from_rgb(0xCB, 0xD5, 0xE1)
    };
    visuals.slider_trailing_fill = true;

    visuals.widgets.inactive.bg_fill = slider_track_bg;
    visuals.widgets.inactive.weak_bg_fill = p.card_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = p.primary_soft;
    visuals.widgets.hovered.weak_bg_fill = p.primary_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5_f32, p.primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    // NOTE: egui uses `widgets.active.fg_stroke.color` for `RichText::strong()`!
    // Must use `p.text_primary` (dark navy in Light Mode, near-white in Dark Mode) so
    // `.strong()` headings are never white-on-white in Light Mode.
    visuals.widgets.active.bg_fill = p.primary_soft;
    visuals.widgets.active.weak_bg_fill = p.primary_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.primary_hover);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.widgets.open.bg_fill = p.subtle_bg;
    visuals.widgets.open.weak_bg_fill = p.subtle_bg;
    visuals.widgets.open.bg_stroke = Stroke::new(1.5_f32, p.primary);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);

    visuals.selection.bg_fill = p.primary;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.slider_width = 180.0;
    style.spacing.slider_rail_height = 8.0;
    ctx.set_style(style);

    p
}
