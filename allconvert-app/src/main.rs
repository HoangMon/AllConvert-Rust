#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod donut_widget;
mod global_drag;
mod issue_reporter;
mod single_instance;
mod theme;
mod tray;
mod updater;

use app::{ActiveView, AllConvertApp, StartupLaunch};
use single_instance::{IpcLaunchPayload, SingleInstanceGuard};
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
        start_hidden_in_tray: false,
        auto_close_after_cli_batch: false,
        after_update_pid: None,
        just_updated_to: None,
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
                let saved = allconvert_core::settings::SettingsStore::load();
                launch.start_hidden_in_tray = saved.start_minimized_to_tray;
            }
            "--convert" => {
                if i + 1 < args.len() {
                    i += 1;
                    launch.convert_preset_name = Some(args[i].clone());
                    launch.auto_close_after_cli_batch = true;
                }
            }
            "--after-update-pid" => {
                if i + 1 < args.len() {
                    i += 1;
                    launch.after_update_pid = args[i].parse::<u32>().ok();
                }
            }
            "--updated" => {
                if i + 1 < args.len() {
                    i += 1;
                    launch.just_updated_to = Some(args[i].clone());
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

fn build_native_options(
    renderer: eframe::Renderer,
    start_hidden: bool,
) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("AllConvert Rust")
        .with_inner_size([1020.0, 640.0])
        .with_min_inner_size([780.0, 520.0])
        .with_drag_and_drop(true);
    if start_hidden {
        // Start parked off-screen so winit keeps pumping global Ctrl+Drag Radial Wheel events
        viewport = viewport.with_position([-32_000.0, -32_000.0]).with_taskbar(false);
    }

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
    // Log, display, and offer 1-click GitHub Issue reporting on any unexpected panic
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("{info}");
        issue_reporter::prompt_and_report_issue(
            "CRASH",
            "AllConvert Rust - Crash Report",
            "Application Crash / Panic",
            &msg,
        );
    }));

    // Single-instance check: if another AllConvert-Rust is already running, forward CLI args/files
    // to its queue and exit immediately so selecting N files in Explorer opens only ONE popup!
    let initial_launch = parse_cli();

    // If relaunched right after an in-place self-update, wait for the old PID to exit
    // and remove the temporary `.old` backup executable before binding single-instance IPC.
    updater::finish_post_update_cleanup(initial_launch.after_update_pid);
    let ipc_payload = IpcLaunchPayload {
        mode: if initial_launch.auto_close_after_cli_batch {
            "convert".to_string()
        } else if initial_launch.initial_view == ActiveView::Wheel {
            "wheel".to_string()
        } else if initial_launch.initial_view == ActiveView::Settings {
            "settings".to_string()
        } else if initial_launch.start_hidden_in_tray {
            "startup".to_string()
        } else {
            "show".to_string()
        },
        preset_name: initial_launch.convert_preset_name.clone(),
        files: initial_launch.files.clone(),
    };

    let Ok(guard) = SingleInstanceGuard::acquire_or_forward(&ipc_payload) else {
        return;
    };
    let single_instance = Arc::new(guard);

    // 1. Try fast native OpenGL (`glow`) first (best startup speed & ~5 MB background RAM)
    let launch_gl = parse_cli();
    let hidden_gl = launch_gl.start_hidden_in_tray;
    let si_gl = single_instance.clone();
    let glow_res = eframe::run_native(
        "AllConvert Rust",
        build_native_options(eframe::Renderer::Glow, hidden_gl),
        Box::new(move |cc| Ok(Box::new(AllConvertApp::new(cc, launch_gl, si_gl)))),
    );

    if let Err(glow_err) = glow_res {
        // 2. Automatic fallback to `wgpu` (DirectX 12 / DirectX 11 / Microsoft WARP software renderer)
        //    so Windows 10/11 VMs (VMware, VirtualBox, Hyper-V, RDP) always launch cleanly!
        let launch_wgpu = parse_cli();
        let hidden_wgpu = launch_wgpu.start_hidden_in_tray;
        let si_wgpu = single_instance.clone();
        let wgpu_res = eframe::run_native(
            "AllConvert Rust",
            build_native_options(eframe::Renderer::Wgpu, hidden_wgpu),
            Box::new(move |cc| Ok(Box::new(AllConvertApp::new(cc, launch_wgpu, si_wgpu)))),
        );

        if let Err(wgpu_err) = wgpu_res {
            let msg = format!(
                "Failed to initialize graphics backend.\nOpenGL (glow): {glow_err}\nDirectX/WGPU: {wgpu_err}"
            );
            issue_reporter::prompt_and_report_issue(
                "GFX",
                "AllConvert Rust - Graphics Error",
                "Graphics Backend Initialization Failed",
                &msg,
            );
        }
    }
}
