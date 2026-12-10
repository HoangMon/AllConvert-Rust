use crate::theme::ThemePalette;
use allconvert_core::donut::{DonutFace, DonutGeometry, DonutSlice};
use egui::{Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Ui, Vec2};

pub struct DonutWheelOutput {
    pub hovered_slice: Option<DonutSlice>,
    pub hovered_hub: bool,
    pub clicked_slice: Option<DonutSlice>,
    pub clicked_idx: Option<usize>,
    pub wheel_flipped: bool,
}

/// Extended version supporting an external cursor position (e.g. Win32 `GetCursorPos` during active OS drag-and-drop).
#[allow(clippy::too_many_arguments)]
pub fn show_donut_wheel_ex(
    ui: &mut Ui,
    palette: &ThemePalette,
    face: &DonutFace,
    center_title: &str,
    center_subtitle: &str,
    radius_outer: f32,
    progress_ratio: Option<f32>,
    external_pointer: Option<Pos2>,
) -> DonutWheelOutput {
    let pad = 18.0_f32;
    let diameter = (radius_outer + pad) * 2.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click());
    let center = rect.center();
    let inner_r = radius_outer * 0.42;
    let slice_count = face.slices.len();

    let pointer_pos = external_pointer.or_else(|| ui.input(|i| i.pointer.hover_pos()));
    let hovered_hub = pointer_pos
        .map(|pos| {
            let dx = pos.x - center.x;
            let dy = pos.y - center.y;
            (dx * dx + dy * dy).sqrt() < inner_r
        })
        .unwrap_or(false);
    let hovered_idx = pointer_pos.and_then(|pos| {
        if rect.expand(16.0).contains(pos) {
            DonutGeometry::hit_test(
                pos.x - center.x,
                pos.y - center.y,
                inner_r,
                radius_outer + 14.0,
                slice_count,
            )
        } else {
            None
        }
    });

    let painter = ui.painter_at(rect);
    let gap_px = 4.0_f32;
    let arc_steps = 18usize;

    for (idx, slice) in face.slices.iter().enumerate() {
        let is_hovered = hovered_idx == Some(idx);
        let anim_id = ui.id().with(("donut_slice", idx));
        let hover_t = ui.ctx().animate_bool_with_time(anim_id, is_hovered, 0.12);

        let (a0, a1) = DonutGeometry::slice_angles(idx, slice_count);
        let (ux, uy) = DonutGeometry::slice_center_dir(idx, slice_count);
        let pop_offset = Vec2::new(ux, uy) * (hover_t * 10.0);
        let slice_center = center + pop_offset;

        let r_in = inner_r + hover_t * 2.0;
        let r_out = radius_outer + hover_t * 6.0;

        let gap_in = (gap_px * 0.5) / r_in.max(1.0);
        let gap_out = (gap_px * 0.5) / r_out.max(1.0);

        let mut pts = Vec::with_capacity((arc_steps + 1) * 2);
        for s in 0..=arc_steps {
            let t = s as f32 / arc_steps as f32;
            let a = (a0 + gap_out) + t * ((a1 - gap_out) - (a0 + gap_out));
            pts.push(Pos2::new(
                slice_center.x + a.cos() * r_out,
                slice_center.y + a.sin() * r_out,
            ));
        }
        for s in (0..=arc_steps).rev() {
            let t = s as f32 / arc_steps as f32;
            let a = (a0 + gap_in) + t * ((a1 - gap_in) - (a0 + gap_in));
            pts.push(Pos2::new(
                slice_center.x + a.cos() * r_in,
                slice_center.y + a.sin() * r_in,
            ));
        }

        let fill = if is_hovered {
            palette.donut_slice_hover
        } else {
            palette.donut_slice_bg
        };
        let border = if is_hovered {
            Stroke::new(1.5_f32, Color32::WHITE)
        } else {
            Stroke::new(1.0_f32, palette.border_light)
        };

        painter.add(Shape::convex_polygon(pts, fill, border));

        let r_mid = (r_in + r_out) * 0.5;
        let label_pos = Pos2::new(slice_center.x + ux * r_mid, slice_center.y + uy * r_mid);
        let fg = if is_hovered {
            Color32::WHITE
        } else {
            palette.text_primary
        };
        let sub_fg = if is_hovered {
            Color32::from_rgba_unmultiplied(255, 255, 255, 220)
        } else {
            palette.text_muted
        };

        if slice.subtitle.is_empty() {
            painter.text(
                label_pos,
                Align2::CENTER_CENTER,
                &slice.label,
                FontId::proportional(14.0),
                fg,
            );
        } else {
            painter.text(
                label_pos - Vec2::new(0.0, 7.0),
                Align2::CENTER_CENTER,
                &slice.label,
                FontId::proportional(14.0),
                fg,
            );
            painter.text(
                label_pos + Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                &slice.subtitle,
                FontId::proportional(11.0),
                sub_fg,
            );
        }
    }

    let hub_r = inner_r - 5.0;
    let hub_stroke = if hovered_hub && progress_ratio.is_none() && external_pointer.is_some() {
        Stroke::new(2.0_f32, palette.danger)
    } else {
        Stroke::new(1.5_f32, palette.border_light)
    };
    painter.circle(center, hub_r, palette.donut_hub_bg, hub_stroke);

    if let Some(p) = progress_ratio {
        let clamped = p.clamp(0.0, 1.0);
        let ring_r = hub_r - 4.5;
        // Background circular track
        painter.circle_stroke(center, ring_r, Stroke::new(4.5_f32, palette.border_light));

        if clamped > 0.001 {
            let segs = 56usize;
            let sweep = clamped * std::f32::consts::TAU;
            let mut arc_pts = Vec::with_capacity(segs + 1);
            for i in 0..=segs {
                let t = i as f32 / segs as f32;
                let a = -std::f32::consts::FRAC_PI_2 + t * sweep;
                arc_pts.push(Pos2::new(
                    center.x + a.cos() * ring_r,
                    center.y + a.sin() * ring_r,
                ));
            }
            let ring_color = if clamped >= 0.999 {
                palette.success
            } else {
                palette.primary
            };
            painter.add(Shape::line(arc_pts, Stroke::new(4.5_f32, ring_color)));
        }
    }

    painter.text(
        center - Vec2::new(0.0, 8.0),
        Align2::CENTER_CENTER,
        center_title,
        FontId::proportional(14.5),
        palette.text_primary,
    );
    painter.text(
        center + Vec2::new(0.0, 10.0),
        Align2::CENTER_CENTER,
        center_subtitle,
        FontId::proportional(11.0),
        palette.text_muted,
    );

    let hovered_slice = hovered_idx.and_then(|idx| face.slices.get(idx).cloned());
    let clicked_idx = if response.clicked() {
        hovered_idx
    } else {
        None
    };
    let clicked_slice = clicked_idx.and_then(|idx| face.slices.get(idx).cloned());

    // Detect single hardware mouse-wheel notch over the donut with 160ms debounce
    // (avoids smooth_scroll_delta double-flipping back to the same face across frames).
    let pointer_in_donut = response.hovered()
        || pointer_pos
            .map(|p| rect.expand(16.0).contains(p))
            .unwrap_or(false);
    let mut wheel_flipped = false;
    if pointer_in_donut {
        let raw_y = ui.input(|i| i.raw_scroll_delta.y);
        if raw_y.abs() > 0.1 {
            let now = ui.input(|i| i.time);
            let cooldown_id = ui.id().with("donut_wheel_flip_time");
            let last_time = ui
                .ctx()
                .data(|d| d.get_temp::<f64>(cooldown_id))
                .unwrap_or(-1.0);
            if now - last_time >= 0.16 {
                ui.ctx().data_mut(|d| d.insert_temp(cooldown_id, now));
                wheel_flipped = true;
            }
        }
    }

    DonutWheelOutput {
        hovered_slice,
        hovered_hub,
        clicked_slice,
        clicked_idx,
        wheel_flipped,
    }
}
