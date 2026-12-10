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

fn show_error_dialog(title: &str, message: &str) {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let mut t: Vec<u16> = OsStr::new(title).encode_wide().collect();
        t.push(0);
        let mut m: Vec<u16> = OsStr::new(message).encode_wide().collect();
        m.push(0);
        unsafe {
            MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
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

fn build_native_options(renderer: eframe::Renderer) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AllConvert Rust")
        .with_inner_size([1020.0, 640.0])
        .with_min_inner_size([780.0, 520.0])
        .with_drag_and_drop(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let mut wgpu_setup = eframe::egui_wgpu::WgpuSetupCreateNew::default();
    wgpu_setup.instance_descriptor.backends = eframe::wgpu::Backends::DX12
        | eframe::wgpu::Backends::VULKAN
        | eframe::wgpu::Backends::GL;
    wgpu_setup.instance_descriptor.flags =
        eframe::wgpu::InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER;
    wgpu_setup.native_adapter_selector = Some(Arc::new(|adapters, surface| {
        // Rank adapters: Hardware/Virtual GPU first, then Microsoft Basic Render Driver (CPU WARP)
        let mut candidates: Vec<&eframe::wgpu::Adapter> = adapters
            .iter()
            .filter(|a| surface.map(|s| a.is_surface_supported(s)).unwrap_or(true))
            .collect();
        if candidates.is_empty() {
            candidates = adapters.iter().collect();
        }
        candidates.sort_by_key(|a| match a.get_info().device_type {
            eframe::wgpu::DeviceType::DiscreteGpu => 0,
            eframe::wgpu::DeviceType::IntegratedGpu => 1,
            eframe::wgpu::DeviceType::VirtualGpu => 2,
            eframe::wgpu::DeviceType::Cpu => 3,
            eframe::wgpu::DeviceType::Other => 4,
        });
        candidates
            .first()
            .copied()
            .cloned()
            .ok_or_else(|| "No DX12 / Vulkan / WARP graphics adapter available".to_string())
    }));

    eframe::NativeOptions {
        viewport,
        renderer,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        depth_buffer: 0,
        stencil_buffer: 0,
        multisampling: 0,
        persist_window: false,
        ..Default::default()
    }
}

fn main() {
    // Log and display any unexpected panic instead of exiting silently
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("AllConvert Rust encountered an unexpected error:\n\n{info}");
        let log_path = allconvert_core::settings::SettingsStore::app_data_dir().join("crash.log");
        if let Some(p) = log_path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&log_path, &msg);
        show_error_dialog("AllConvert Rust - Error", &msg);
    }));

    // 1. Try fast native OpenGL (`glow`) first (best startup speed & ~5 MB background RAM)
    let launch_gl = parse_cli();
    let glow_res = eframe::run_native(
        "AllConvert Rust",
        build_native_options(eframe::Renderer::Glow),
        Box::new(move |cc| Ok(Box::new(AllConvertApp::new(cc, launch_gl)))),
    );

    if let Err(glow_err) = glow_res {
        // 2. Automatic fallback to `wgpu` (DirectX 12 / DirectX 11 / Microsoft WARP software renderer)
        //    so Windows 10/11 VMs (VMware, VirtualBox, Hyper-V, RDP) always launch cleanly!
        let launch_wgpu = parse_cli();
        let wgpu_res = eframe::run_native(
            "AllConvert Rust",
            build_native_options(eframe::Renderer::Wgpu),
            Box::new(move |cc| Ok(Box::new(AllConvertApp::new(cc, launch_wgpu)))),
        );

        if let Err(wgpu_err) = wgpu_res {
            let msg = format!(
                "Failed to initialize graphics backend.\n\nOpenGL (glow): {glow_err}\nDirectX/WGPU: {wgpu_err}"
            );
            show_error_dialog("AllConvert Rust - Graphics Error", &msg);
        }
    }
}
