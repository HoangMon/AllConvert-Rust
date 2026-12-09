#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod donut_widget;
mod global_drag;
mod theme;

use app::{ActiveView, AllConvertApp, StartupLaunch};
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Arc;

const APP_ICON_ICO: &[u8] = include_bytes!("../assets/AppIcon.ico");

fn load_window_icon() -> Option<Arc<egui::IconData>> {
    let icon_dir = ico::IconDir::read(Cursor::new(APP_ICON_ICO)).ok()?;
    let best_entry = icon_dir
        .entries()
        .iter()
        .max_by_key(|e| (e.width(), e.height(), e.bits_per_pixel()))?;
    let decoded = best_entry.decode().ok()?;
    Some(Arc::new(egui::IconData {
        rgba: decoded.rgba_data().to_vec(),
        width: decoded.width(),
        height: decoded.height(),
    }))
}

fn parse_cli() -> StartupLaunch {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut launch = StartupLaunch {
        initial_view: ActiveView::Convert,
        convert_preset_name: None,
        files: Vec::new(),
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--wheel" => {
                launch.initial_view = ActiveView::Wheel;
            }
            "--settings" => {
                launch.initial_view = ActiveView::Settings;
            }
            "--startup" => {
                launch.initial_view = ActiveView::Convert;
            }
            "--convert" => {
                if i + 1 < args.len() {
                    i += 1;
                    launch.convert_preset_name = Some(args[i].clone());
                }
            }
            other => {
                let p = PathBuf::from(other);
                if p.exists() {
                    launch.files.push(p);
                }
            }
        }
        i += 1;
    }
    launch
}

fn main() -> eframe::Result<()> {
    let launch = parse_cli();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AllConvert Rust")
        .with_inner_size([1020.0, 640.0])
        .with_min_inner_size([780.0, 520.0])
        .with_drag_and_drop(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        depth_buffer: 0,
        stencil_buffer: 0,
        multisampling: 0,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "AllConvert Rust",
        native_options,
        Box::new(move |cc| Ok(Box::new(AllConvertApp::new(cc, launch)))),
    )
}
