use crate::donut_widget::show_donut_wheel_ex;
use crate::global_drag::{GlobalDragEvent, GlobalDragWatcher};
use crate::issue_reporter::{self, FreezeWatchdog};
use crate::single_instance::SingleInstanceGuard;
use crate::theme::{apply_theme, configure_vietnamese_fonts, ThemePalette};
use crate::tray::{self, SystemTray, TrayEvent};
use crate::updater::{self, ReleaseInfo, UpdateCheckOutcome};
use allconvert_core::donut::{DonutFace, DonutProfileSelector, DonutSlice, RadialWheelConfig};
use allconvert_core::engines::ffmpeg_engine::FfmpegEngine;
use allconvert_core::engines::pdf_engine::PdfEngine;
use allconvert_core::i18n::{
    tr, tr_hw_accel, tr_pdf_fit, tr_pdf_orientation, tr_pdf_size, tr_post_action, Lang,
};
use allconvert_core::models::{
    AppSettings, ConversionPreset, FileCategory, HardwareAccelerationMode,
    InputPostConversionAction, JobStatus, OutputType, PdfFitMode, PdfPageOrientation,
    PdfPageSizeMode,
};
use allconvert_core::queue::ConversionManager;
use allconvert_core::settings::SettingsStore;
use allconvert_core::template::OutputPathTemplateEngine;
use allconvert_core::windows_integration::WindowsIntegration;
use egui::{
    Align, Color32, ComboBox, CornerRadius, Frame, Key, Layout, Margin, RichText, ScrollArea,
    Stroke, Ui, Vec2,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Convert,
    Wheel,
    Settings,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Presets,
    RadialWheel,
    Diagnostics,
}

pub struct StartupLaunch {
    pub initial_view: ActiveView,
    pub convert_preset_name: Option<String>,
    pub files: Vec<PathBuf>,
    pub start_hidden_in_tray: bool,
    pub auto_close_after_cli_batch: bool,
    pub after_update_pid: Option<u32>,
    pub just_updated_to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AutoCloseMode {
    ExitApp,
    HideToTray,
}

#[derive(Default)]
struct FfmpegDownloadState {
    progress: f32,
    detail: String,
    result: Option<Result<PathBuf, String>>,
}

#[derive(Default)]
struct UpdateDownloadState {
    progress: f32,
    detail: String,
    result: Option<Result<PathBuf, String>>,
}

enum UpdateCheckMsg {
    Finished {
        manual: bool,
        outcome: Result<UpdateCheckOutcome, String>,
    },
}

enum DialogResult {
    PickedFilesForPreset(Vec<PathBuf>, ConversionPreset),
    ExportPresets(PathBuf),
    ImportPresets(PathBuf),
    PickedFfmpeg(PathBuf),
    PickedPdfium(PathBuf),
}

struct FloatingWheelState {
    anchor_pos: egui::Pos2,
    category: FileCategory,
    face_idx: usize,
    hovered_files: Vec<PathBuf>,
    last_hovered_slice: Option<DonutSlice>,
    hovered_hub: bool,
    released_at: Option<std::time::Instant>,
    active_job_ids: Vec<String>,
    active_target_label: String,
    completed_at: Option<std::time::Instant>,
}

pub struct AllConvertApp {
    settings: AppSettings,
    manager: ConversionManager,
    drag_watcher: GlobalDragWatcher,
    freeze_watchdog: FreezeWatchdog,
    tray: SystemTray,
    single_instance: Arc<SingleInstanceGuard>,
    allow_true_close: bool,
    window_visible: bool,
    auto_close_mode: Option<AutoCloseMode>,
    all_done_since: Option<std::time::Instant>,
    floating_overlay: Option<FloatingWheelState>,
    view: ActiveView,
    settings_tab: SettingsTab,
    selected_preset_idx: usize,
    editing_preset_idx: usize,
    donut_category: FileCategory,
    donut_face_idx: usize,
    pending_wheel_files: Vec<PathBuf>,
    toast_message: Option<(String, bool)>,
    ffmpeg_download: Arc<Mutex<FfmpegDownloadState>>,
    is_downloading_ffmpeg: bool,
    ffmpeg_cancel: Arc<std::sync::atomic::AtomicBool>,
    pdfium_download: Arc<Mutex<FfmpegDownloadState>>,
    is_downloading_pdfium: bool,
    pdfium_cancel: Arc<std::sync::atomic::AtomicBool>,
    update_check_tx: std::sync::mpsc::Sender<UpdateCheckMsg>,
    update_check_rx: std::sync::mpsc::Receiver<UpdateCheckMsg>,
    is_checking_update: bool,
    update_status_msg: Option<(String, bool)>,
    available_update: Option<ReleaseInfo>,
    show_update_modal: bool,
    update_download: Arc<Mutex<UpdateDownloadState>>,
    is_downloading_update: bool,
    update_download_error: Option<String>,
    update_completed_version: Option<String>,
    dialog_tx: std::sync::mpsc::Sender<DialogResult>,
    dialog_rx: std::sync::mpsc::Receiver<DialogResult>,
    dialog_open: Arc<std::sync::atomic::AtomicBool>,
    input_exts_buffer: String,
    last_edited_preset_id: String,
    selected_job_ids: HashSet<String>,
    wheel_edit_cat: FileCategory,
    wheel_edit_face: usize,
    wheel_edit_slice: usize,
    home_drag_hover_files: Vec<PathBuf>,
    home_wheel_hovered_slice: Option<DonutSlice>,
    home_wheel_hovered_hub: bool,
    applied_dark_mode: Option<bool>,
    cached_palette: ThemePalette,
    started_at: std::time::Instant,
    startup_trimmed: bool,
    was_background: bool,
    last_mem_trim: std::time::Instant,
}

impl AllConvertApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        launch: StartupLaunch,
        single_instance: Arc<SingleInstanceGuard>,
    ) -> Self {
        single_instance.attach_repaint_ctx(cc.egui_ctx.clone());
        configure_vietnamese_fonts(&cc.egui_ctx);
        let mut settings = SettingsStore::load();
        settings.start_with_windows = WindowsIntegration::is_start_with_windows_enabled();
        let cached_palette = apply_theme(&cc.egui_ctx, settings.dark_mode);
        let initial_dark = settings.dark_mode;

        let manager = ConversionManager::new();
        manager.log("AllConvert Rust initialized.");

        let drag_watcher =
            GlobalDragWatcher::start(settings.enable_ctrl_drag_wheel, cc.egui_ctx.clone());
        let (dialog_tx, dialog_rx) = std::sync::mpsc::channel();
        let (update_check_tx, update_check_rx) = std::sync::mpsc::channel();

        let mut app = Self {
            settings,
            manager,
            drag_watcher,
            freeze_watchdog: FreezeWatchdog::start(),
            tray: SystemTray::start(cc.egui_ctx.clone()),
            single_instance,
            allow_true_close: false,
            window_visible: !launch.start_hidden_in_tray,
            auto_close_mode: if launch.auto_close_after_cli_batch {
                Some(AutoCloseMode::ExitApp)
            } else {
                None
            },
            all_done_since: None,
            floating_overlay: None,
            view: launch.initial_view,
            settings_tab: SettingsTab::General,
            selected_preset_idx: 0,
            editing_preset_idx: 0,
            donut_category: FileCategory::Image,
            donut_face_idx: 0,
            pending_wheel_files: Vec::new(),
            toast_message: None,
            ffmpeg_download: Arc::new(Mutex::new(FfmpegDownloadState::default())),
            is_downloading_ffmpeg: false,
            ffmpeg_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            pdfium_download: Arc::new(Mutex::new(FfmpegDownloadState::default())),
            is_downloading_pdfium: false,
            pdfium_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            update_check_tx,
            update_check_rx,
            is_checking_update: false,
            update_status_msg: None,
            available_update: None,
            show_update_modal: false,
            update_download: Arc::new(Mutex::new(UpdateDownloadState::default())),
            is_downloading_update: false,
            update_download_error: None,
            update_completed_version: launch.just_updated_to,
            dialog_tx,
            dialog_rx,
            dialog_open: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            input_exts_buffer: String::new(),
            last_edited_preset_id: String::new(),
            selected_job_ids: HashSet::new(),
            wheel_edit_cat: FileCategory::Image,
            wheel_edit_face: 0,
            wheel_edit_slice: 0,
            home_drag_hover_files: Vec::new(),
            home_wheel_hovered_slice: None,
            home_wheel_hovered_hub: false,
            applied_dark_mode: Some(initial_dark),
            cached_palette,
            started_at: std::time::Instant::now(),
            startup_trimmed: false,
            was_background: false,
            last_mem_trim: std::time::Instant::now(),
        };

        if !launch.files.is_empty() {
            app.donut_category = DonutProfileSelector::dominant_category(&launch.files);
            if let Some(preset_name) = launch.convert_preset_name {
                let preset = app
                    .settings
                    .presets
                    .iter()
                    .find(|p| p.full_name.eq_ignore_ascii_case(&preset_name))
                    .cloned()
                    .unwrap_or_else(|| app.settings.presets[0].clone());
                app.manager
                    .enqueue_batch(launch.files, preset, app.settings.clone());
            } else if launch.initial_view == ActiveView::Wheel {
                app.pending_wheel_files = launch.files;
            } else {
                let preset = app.current_preset();
                app.manager
                    .enqueue_batch(launch.files, preset, app.settings.clone());
            }
        }

        // Check FFmpeg on startup; only auto-download if user enabled `auto_download_ffmpeg`
        if app.settings.auto_download_ffmpeg
            && FfmpegEngine::find_ffmpeg(&app.settings.custom_ffmpeg_path).is_none()
        {
            app.manager
                .log("FFmpeg not found on startup — auto-downloading to local tools folder...");
            app.start_ffmpeg_download(cc.egui_ctx.clone());
        }

        // Optional PDFium auto-download on startup (off by default; user can also pick external dll)
        if app.settings.auto_download_pdfium
            && PdfEngine::find_pdfium_dll_with_custom(&app.settings.custom_pdfium_path).is_none()
        {
            app.manager
                .log("pdfium.dll not found on startup — auto-downloading from mirror...");
            app.start_pdfium_download(cc.egui_ctx.clone());
        }

        // Automatically check GitHub Releases in the background (delayed 1.5s so startup stays instant)
        if app.settings.auto_check_updates && !launch.auto_close_after_cli_batch {
            app.start_update_check(cc.egui_ctx.clone(), false);
        }

        app
    }

    fn lang(&self) -> Lang {
        Lang::from_code(&self.settings.language)
    }

    fn current_preset(&self) -> ConversionPreset {
        self.settings
            .presets
            .get(self.selected_preset_idx)
            .cloned()
            .unwrap_or_default()
    }

    fn pick_and_enqueue_files(&mut self, ctx: &egui::Context, preset: ConversionPreset) {
        use std::sync::atomic::Ordering;
        if self.dialog_open.swap(true, Ordering::SeqCst) {
            return;
        }
        let tx = self.dialog_tx.clone();
        let open_flag = self.dialog_open.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new().pick_files();
            open_flag.store(false, Ordering::SeqCst);
            if let Some(files) = picked {
                if !files.is_empty() {
                    let _ = tx.send(DialogResult::PickedFilesForPreset(files, preset));
                }
            }
            repaint_ctx.request_repaint();
        });
    }

    fn spawn_export_presets_dialog(&mut self, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        if self.dialog_open.swap(true, Ordering::SeqCst) {
            return;
        }
        let tx = self.dialog_tx.clone();
        let open_flag = self.dialog_open.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let dest = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .set_file_name("allconvert_presets.json")
                .save_file();
            open_flag.store(false, Ordering::SeqCst);
            if let Some(path) = dest {
                let _ = tx.send(DialogResult::ExportPresets(path));
            }
            repaint_ctx.request_repaint();
        });
    }

    fn spawn_import_presets_dialog(&mut self, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        if self.dialog_open.swap(true, Ordering::SeqCst) {
            return;
        }
        let tx = self.dialog_tx.clone();
        let open_flag = self.dialog_open.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let src = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .pick_file();
            open_flag.store(false, Ordering::SeqCst);
            if let Some(path) = src {
                let _ = tx.send(DialogResult::ImportPresets(path));
            }
            repaint_ctx.request_repaint();
        });
    }

    fn poll_dialog_results(&mut self) {
        while let Ok(res) = self.dialog_rx.try_recv() {
            match res {
                DialogResult::PickedFilesForPreset(files, preset) => {
                    if !files.is_empty() {
                        self.donut_category = DonutProfileSelector::dominant_category(&files);
                        self.manager
                            .enqueue_batch(files, preset, self.settings.clone());
                    }
                }
                DialogResult::ExportPresets(dest) => {
                    let _ = SettingsStore::export_presets(&self.settings.presets, &dest);
                }
                DialogResult::ImportPresets(src) => {
                    if let Ok(imported) = SettingsStore::import_presets(&src) {
                        self.settings.presets.extend(imported);
                    }
                }
                DialogResult::PickedFfmpeg(path) => {
                    self.settings.custom_ffmpeg_path = path.to_string_lossy().to_string();
                    let _ = SettingsStore::save(&self.settings);
                    self.manager.log(format!(
                        "Custom FFmpeg path set to {}",
                        self.settings.custom_ffmpeg_path
                    ));
                    self.toast_message = Some((
                        format!("FFmpeg: {}", self.settings.custom_ffmpeg_path),
                        false,
                    ));
                }
                DialogResult::PickedPdfium(path) => {
                    self.settings.custom_pdfium_path = path.to_string_lossy().to_string();
                    let _ = SettingsStore::save(&self.settings);
                    self.manager.log(format!(
                        "Custom PDFium path set to {}",
                        self.settings.custom_pdfium_path
                    ));
                    self.toast_message = Some((
                        format!("PDFium: {}", self.settings.custom_pdfium_path),
                        false,
                    ));
                }
            }
        }
    }

    fn spawn_browse_ffmpeg_dialog(&mut self, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        if self.dialog_open.swap(true, Ordering::SeqCst) {
            return;
        }
        let tx = self.dialog_tx.clone();
        let open_flag = self.dialog_open.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter("FFmpeg Executable", &["exe"])
                .pick_file();
            open_flag.store(false, Ordering::SeqCst);
            if let Some(path) = picked {
                let _ = tx.send(DialogResult::PickedFfmpeg(path));
            }
            repaint_ctx.request_repaint();
        });
    }

    fn spawn_browse_pdfium_dialog(&mut self, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        if self.dialog_open.swap(true, Ordering::SeqCst) {
            return;
        }
        let tx = self.dialog_tx.clone();
        let open_flag = self.dialog_open.clone();
        let repaint_ctx = ctx.clone();
        std::thread::spawn(move || {
            let picked = rfd::FileDialog::new()
                .add_filter("PDFium Library", &["dll"])
                .pick_file();
            open_flag.store(false, Ordering::SeqCst);
            if let Some(path) = picked {
                let _ = tx.send(DialogResult::PickedPdfium(path));
            }
            repaint_ctx.request_repaint();
        });
    }

    fn open_tools_folder(&self) {
        let dir = SettingsStore::tools_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::process::Command::new("explorer").arg(&dir).spawn();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mut open_files_shortcut = false;
        ctx.input(|i| {
            if i.modifiers.ctrl && i.key_pressed(Key::O) {
                open_files_shortcut = true;
            }
            if i.modifiers.ctrl && i.key_pressed(Key::Space) {
                self.view = if self.view == ActiveView::Wheel {
                    ActiveView::Convert
                } else {
                    ActiveView::Wheel
                };
            }
            if i.key_pressed(Key::F2) {
                self.view = ActiveView::Settings;
            }
            if i.modifiers.ctrl && i.key_pressed(Key::L) {
                self.view = ActiveView::Settings;
                self.settings_tab = SettingsTab::Diagnostics;
            }
            if i.key_pressed(Key::F1) {
                self.view = ActiveView::Help;
            }
            if i.key_pressed(Key::Escape) && self.view != ActiveView::Convert {
                self.view = ActiveView::Convert;
            }
        });
        if open_files_shortcut {
            let p = self.current_preset();
            self.pick_and_enqueue_files(ctx, p);
        }

        // Consume Tab cleanly when not typing in a text field so egui never cycles focus across random UI controls
        if !ctx.wants_keyboard_input() {
            let tab_pressed = ctx.input_mut(|i| {
                let normal = i.consume_key(egui::Modifiers::NONE, Key::Tab);
                let shift = i.consume_key(egui::Modifiers::SHIFT, Key::Tab);
                i.events
                    .retain(|e| !matches!(e, egui::Event::Key { key: Key::Tab, .. }));
                normal || shift
            });
            if tab_pressed {
                if self.view == ActiveView::Wheel || self.view == ActiveView::Convert {
                    let count = self
                        .settings
                        .radial_wheel
                        .faces_for(self.donut_category)
                        .len()
                        .max(1);
                    self.donut_face_idx = (self.donut_face_idx + 1) % count;
                }
                ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let hovered: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .hovered_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        let is_hovering_os_drag = ctx.input(|i| !i.raw.hovered_files.is_empty());

        if is_hovering_os_drag {
            if !hovered.is_empty() {
                let detected = DonutProfileSelector::dominant_category(&hovered);
                if detected != self.donut_category {
                    self.donut_category = detected;
                    self.donut_face_idx = 0;
                }
                self.home_drag_hover_files = hovered;
            }
            // Keep 60fps smooth slice pop-out tracking while dragging a file from Windows Explorer
            ctx.request_repaint_after(std::time::Duration::from_millis(25));
        } else {
            self.home_drag_hover_files.clear();
        }

        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.donut_category = DonutProfileSelector::dominant_category(&dropped);
            if self.view == ActiveView::Wheel {
                if let Some(slice) = self.home_wheel_hovered_slice.clone() {
                    self.manager
                        .enqueue_batch(dropped, slice.preset, self.settings.clone());
                    self.view = ActiveView::Convert;
                } else if !self.home_wheel_hovered_hub {
                    self.pending_wheel_files = dropped;
                }
            } else if self.home_wheel_hovered_hub {
                // Dropped directly into the center hub of the embedded Radial Wheel -> Cancel!
            } else if let Some(slice) = self.home_wheel_hovered_slice.clone() {
                // Dropped onto a specific slice of the embedded Radial Wheel -> convert with that slice!
                self.manager
                    .enqueue_batch(dropped, slice.preset, self.settings.clone());
            } else {
                // Dropped onto the queue / elsewhere -> convert with selected dropdown preset
                let preset = self.current_preset();
                self.manager
                    .enqueue_batch(dropped, preset, self.settings.clone());
            }
            self.home_drag_hover_files.clear();
            self.home_wheel_hovered_slice = None;
            self.home_wheel_hovered_hub = false;
        }
    }

    fn start_ffmpeg_download(&mut self, repaint_ctx: egui::Context) {
        use std::sync::atomic::Ordering;
        if self.is_downloading_ffmpeg {
            return;
        }
        self.is_downloading_ffmpeg = true;
        self.ffmpeg_cancel.store(false, Ordering::SeqCst);
        if let Ok(mut st) = self.ffmpeg_download.lock() {
            st.progress = 0.01;
            st.detail = String::new();
            st.result = None;
        }
        let state_arc = self.ffmpeg_download.clone();
        let cancel_arc = self.ffmpeg_cancel.clone();
        std::thread::spawn(move || {
            let p_state = state_arc.clone();
            let p_ctx = repaint_ctx.clone();
            let res = FfmpegEngine::download_ffmpeg_with_progress(cancel_arc, move |pct, detail| {
                if let Ok(mut st) = p_state.lock() {
                    st.progress = pct;
                    st.detail = detail;
                }
                p_ctx.request_repaint();
            });
            if let Ok(mut st) = state_arc.lock() {
                st.progress = if res.is_ok() { 1.0 } else { 0.0 };
                st.result = Some(res);
            }
            repaint_ctx.request_repaint();
        });
    }

    fn cancel_ffmpeg_download(&mut self) {
        self.ffmpeg_cancel
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.manager.log("Canceling FFmpeg download...");
    }

    fn start_pdfium_download(&mut self, repaint_ctx: egui::Context) {
        use std::sync::atomic::Ordering;
        if self.is_downloading_pdfium {
            return;
        }
        self.is_downloading_pdfium = true;
        self.pdfium_cancel.store(false, Ordering::SeqCst);
        if let Ok(mut st) = self.pdfium_download.lock() {
            st.progress = 0.01;
            st.detail = String::new();
            st.result = None;
        }
        let state_arc = self.pdfium_download.clone();
        let cancel_arc = self.pdfium_cancel.clone();
        std::thread::spawn(move || {
            let p_state = state_arc.clone();
            let p_ctx = repaint_ctx.clone();
            let res = PdfEngine::download_pdfium_with_progress(cancel_arc, move |pct, detail| {
                if let Ok(mut st) = p_state.lock() {
                    st.progress = pct;
                    st.detail = detail;
                }
                p_ctx.request_repaint();
            });
            if let Ok(mut st) = state_arc.lock() {
                st.progress = if res.is_ok() { 1.0 } else { 0.0 };
                st.result = Some(res);
            }
            repaint_ctx.request_repaint();
        });
    }

    fn cancel_pdfium_download(&mut self) {
        self.pdfium_cancel
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.manager.log("Canceling PDFium download...");
    }

    fn pdfium_progress_label(&self, lang: Lang) -> (f32, String) {
        if let Ok(st) = self.pdfium_download.lock() {
            let text = match st.detail.as_str() {
                "EXTRACTING" => tr(lang, "msg.pdfium_extracting").to_string(),
                "INSTALLING" | "DONE" => tr(lang, "msg.pdfium_installing").to_string(),
                "" => format!("{}...", tr(lang, "msg.pdfium_downloading")),
                other => format!("{}: {}", tr(lang, "msg.pdfium_downloading"), other),
            };
            return (st.progress.clamp(0.0, 1.0), text);
        }
        (0.0, tr(lang, "msg.pdfium_downloading").to_string())
    }

    fn ffmpeg_progress_label(&self, lang: Lang) -> (f32, String) {
        if let Ok(st) = self.ffmpeg_download.lock() {
            let text = match st.detail.as_str() {
                "EXTRACTING" => tr(lang, "msg.ffmpeg_extracting").to_string(),
                "INSTALLING" | "DONE" => tr(lang, "msg.ffmpeg_installing").to_string(),
                "" => format!("{}...", tr(lang, "msg.ffmpeg_downloading")),
                other => format!("{}: {}", tr(lang, "msg.ffmpeg_downloading"), other),
            };
            return (st.progress.clamp(0.0, 1.0), text);
        }
        (0.0, tr(lang, "msg.ffmpeg_downloading").to_string())
    }

    fn poll_ffmpeg_download(&mut self) {
        let lang = self.lang();
        if self.is_downloading_ffmpeg {
            if let Ok(mut st) = self.ffmpeg_download.lock() {
                if let Some(res) = st.result.take() {
                    self.is_downloading_ffmpeg = false;
                    match res {
                        Ok(path) => {
                            self.manager
                                .log(format!("FFmpeg downloaded to {}", path.display()));
                            self.toast_message =
                                Some((format!("FFmpeg ready: {}", path.display()), false));
                        }
                        Err(e) if e == "CANCELED" => {
                            self.manager.log("FFmpeg download canceled by user.");
                            self.toast_message =
                                Some((tr(lang, "msg.ffmpeg_canceled").to_string(), false));
                        }
                        Err(e) => {
                            self.manager.log(format!("FFmpeg download error: {e}"));
                            self.toast_message = Some((e, true));
                        }
                    }
                }
            }
        }
        if self.is_downloading_pdfium {
            if let Ok(mut st) = self.pdfium_download.lock() {
                if let Some(res) = st.result.take() {
                    self.is_downloading_pdfium = false;
                    match res {
                        Ok(path) => {
                            self.manager
                                .log(format!("PDFium downloaded to {}", path.display()));
                            self.toast_message =
                                Some((format!("PDFium ready: {}", path.display()), false));
                        }
                        Err(e) if e == "CANCELED" => {
                            self.manager.log("PDFium download canceled by user.");
                            self.toast_message =
                                Some((tr(lang, "msg.pdfium_canceled").to_string(), false));
                        }
                        Err(e) => {
                            self.manager.log(format!("PDFium download error: {e}"));
                            self.toast_message = Some((e, true));
                        }
                    }
                }
            }
        }
    }

    fn start_update_check(&mut self, repaint_ctx: egui::Context, manual: bool) {
        if self.is_checking_update || self.is_downloading_update {
            return;
        }
        self.is_checking_update = true;
        if manual {
            let lang = self.lang();
            self.update_status_msg = Some((tr(lang, "update.checking").to_string(), false));
        }
        let tx = self.update_check_tx.clone();
        std::thread::spawn(move || {
            if !manual {
                std::thread::sleep(std::time::Duration::from_millis(1500));
            }
            let outcome = updater::check_latest_release();
            let _ = tx.send(UpdateCheckMsg::Finished { manual, outcome });
            repaint_ctx.request_repaint();
        });
    }

    fn start_update_download(&mut self, repaint_ctx: egui::Context, release: ReleaseInfo) {
        if self.is_downloading_update {
            return;
        }
        self.is_downloading_update = true;
        self.update_download_error = None;
        if let Ok(mut st) = self.update_download.lock() {
            st.progress = 0.02;
            st.detail.clear();
            st.result = None;
        }
        let state_arc = self.update_download.clone();
        std::thread::spawn(move || {
            let p_state = state_arc.clone();
            let p_ctx = repaint_ctx.clone();
            let res = updater::download_and_prepare_update(&release, move |pct, detail| {
                if let Ok(mut st) = p_state.lock() {
                    st.progress = pct;
                    st.detail = detail;
                }
                p_ctx.request_repaint();
            });
            if let Ok(mut st) = state_arc.lock() {
                st.progress = if res.is_ok() { 1.0 } else { 0.0 };
                st.result = Some(res);
            }
            repaint_ctx.request_repaint();
        });
    }

    fn poll_update_events(&mut self, ctx: &egui::Context) {
        let lang = self.lang();
        while let Ok(msg) = self.update_check_rx.try_recv() {
            match msg {
                UpdateCheckMsg::Finished { manual, outcome } => {
                    self.is_checking_update = false;
                    match outcome {
                        Ok(UpdateCheckOutcome::UpdateAvailable(info)) => {
                            self.manager.log(format!(
                                "Update available on GitHub Releases: {} (current {})",
                                info.tag_name,
                                updater::CURRENT_VERSION
                            ));
                            self.update_status_msg = Some((
                                format!("{} {}", tr(lang, "update.modal_title"), info.tag_name),
                                false,
                            ));
                            self.available_update = Some(info);
                            self.show_update_modal = true;
                            if !self.window_visible {
                                self.window_visible = true;
                                tray::restore_main_window_win32();
                                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                            }
                        }
                        Ok(UpdateCheckOutcome::UpToDate { latest_tag }) => {
                            if manual {
                                self.update_status_msg = Some((
                                    format!("{} ({latest_tag})", tr(lang, "update.up_to_date")),
                                    false,
                                ));
                            }
                        }
                        Err(e) => {
                            self.manager.log(format!("Update check failed: {e}"));
                            if manual {
                                self.update_status_msg = Some((e, true));
                            }
                        }
                    }
                }
            }
        }

        if self.is_downloading_update {
            let taken = self
                .update_download
                .lock()
                .ok()
                .and_then(|mut st| st.result.take());
            if let Some(res) = taken {
                self.is_downloading_update = false;
                match res {
                    Ok(staged_exe) => {
                        let new_tag = self
                            .available_update
                            .as_ref()
                            .map(|r| r.tag_name.clone())
                            .unwrap_or_else(|| updater::CURRENT_VERSION.to_string());
                        self.manager.log(format!(
                            "Update staged at {} — applying live self-update to {new_tag} and restarting...",
                            staged_exe.display()
                        ));
                        match updater::apply_update_and_relaunch(&staged_exe, &new_tag) {
                            Ok(()) => {
                                self.tray.shutdown();
                                std::process::exit(0);
                            }
                            Err(e) => {
                                self.update_download_error = Some(e);
                            }
                        }
                    }
                    Err(e) => {
                        self.manager.log(format!("Update download failed: {e}"));
                        self.update_download_error = Some(e);
                    }
                }
            }
        }
    }

    fn render_update_modal(&mut self, ctx: &egui::Context, palette: &ThemePalette) {
        if !self.show_update_modal {
            return;
        }
        let Some(release) = self.available_update.clone() else {
            self.show_update_modal = false;
            return;
        };
        let lang = self.lang();
        let mut close_modal = false;
        let mut start_download = false;

        egui::Window::new(tr(lang, "update.modal_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(460.0, 0.0))
            .frame(
                Frame::new()
                    .fill(palette.card_bg)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.2_f32, palette.primary))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(palette.primary_soft)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{}  ->  {}",
                                    updater::CURRENT_VERSION,
                                    release.tag_name
                                ))
                                .strong()
                                .color(palette.primary),
                            );
                        });
                    if release.asset_size_bytes > 0 {
                        ui.label(
                            RichText::new(format!(
                                "{} ({})",
                                release.asset_name,
                                format_bytes(release.asset_size_bytes)
                            ))
                            .size(12.0)
                            .color(palette.text_muted),
                        );
                    }
                });

                ui.add_space(10.0);
                ui.label(
                    RichText::new(tr(lang, "update.prompt_question"))
                        .size(13.5)
                        .color(palette.text_primary),
                );

                if !release.notes.is_empty() {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(tr(lang, "update.release_notes"))
                            .size(12.0)
                            .strong()
                            .color(palette.text_secondary),
                    );
                    ui.add_space(4.0);
                    Frame::new()
                        .fill(palette.subtle_bg)
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, palette.border_light))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ScrollArea::vertical()
                                .id_salt("update_notes_scroll")
                                .max_height(150.0)
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(&release.notes)
                                            .size(12.0)
                                            .color(palette.text_secondary),
                                    );
                                });
                        });
                }

                if self.is_downloading_update {
                    ui.add_space(12.0);
                    let (pct, detail) = self
                        .update_download
                        .lock()
                        .map(|st| (st.progress.clamp(0.0, 1.0), st.detail.clone()))
                        .unwrap_or((0.0, String::new()));
                    let status_text = match detail.as_str() {
                        "VERIFYING" | "READY" => tr(lang, "update.applying").to_string(),
                        "" => tr(lang, "update.downloading").to_string(),
                        other => format!("{} ({other})", tr(lang, "update.downloading")),
                    };
                    ui.add(
                        egui::ProgressBar::new(pct)
                            .desired_width(ui.available_width())
                            .desired_height(18.0)
                            .fill(palette.primary)
                            .text(RichText::new(status_text).size(11.5).color(Color32::WHITE)),
                    );
                } else if let Some(err) = &self.update_download_error {
                    ui.add_space(10.0);
                    ui.label(RichText::new(err).size(12.0).color(palette.danger));
                }

                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let update_label = if self.update_download_error.is_some() {
                        tr(lang, "update.btn_retry")
                    } else {
                        tr(lang, "update.btn_update_now")
                    };
                    let primary_btn = egui::Button::new(
                        RichText::new(update_label)
                            .size(13.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(palette.primary)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(124.0, 34.0));
                    if ui
                        .add_enabled(!self.is_downloading_update, primary_btn)
                        .clicked()
                    {
                        start_download = true;
                    }

                    let later_btn = egui::Button::new(
                        RichText::new(tr(lang, "update.btn_later"))
                            .size(13.0)
                            .color(palette.text_primary),
                    )
                    .fill(palette.subtle_bg)
                    .stroke(Stroke::new(1.0_f32, palette.border_strong))
                    .min_size(Vec2::new(92.0, 34.0));
                    if ui
                        .add_enabled(!self.is_downloading_update, later_btn)
                        .clicked()
                    {
                        close_modal = true;
                    }
                });
            });

        if start_download {
            self.start_update_download(ctx.clone(), release);
        }
        if close_modal {
            self.show_update_modal = false;
            self.update_download_error = None;
        }
    }

    fn render_update_completed_modal(&mut self, ctx: &egui::Context, palette: &ThemePalette) {
        let Some(ver) = self.update_completed_version.clone() else {
            return;
        };
        let lang = self.lang();
        let mut dismiss = false;

        egui::Window::new(tr(lang, "update.completed_title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(400.0, 0.0))
            .frame(
                Frame::new()
                    .fill(palette.card_bg)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.2_f32, palette.success))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                Frame::new()
                    .fill(palette.success_soft)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("AllConvert Rust {ver}"))
                                .strong()
                                .color(palette.success),
                        );
                    });

                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("{} {ver}.", tr(lang, "update.completed_msg")))
                        .size(13.5)
                        .color(palette.text_primary),
                );

                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ok_btn = egui::Button::new(
                        RichText::new(tr(lang, "btn.ok"))
                            .size(13.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(palette.primary)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(96.0, 32.0));
                    if ui.add(ok_btn).clicked() {
                        dismiss = true;
                    }
                });
            });

        if dismiss {
            self.update_completed_version = None;
        }
    }

    fn poll_global_drag_events(&mut self, ctx: &egui::Context) {
        const OVERLAY_SIZE: f32 = 380.0;
        let ppp = ctx.pixels_per_point().max(0.5);

        for ev in self.drag_watcher.drain_events() {
            match ev {
                GlobalDragEvent::CtrlDragStarted { screen_x, screen_y } => {
                    if self.dialog_open.load(std::sync::atomic::Ordering::Relaxed) {
                        continue;
                    }
                    let x = ((screen_x as f32 / ppp) - OVERLAY_SIZE * 0.5).max(8.0);
                    let y = ((screen_y as f32 / ppp) - OVERLAY_SIZE * 0.5).max(8.0);
                    self.floating_overlay = Some(FloatingWheelState {
                        anchor_pos: egui::pos2(x, y),
                        category: self.donut_category,
                        face_idx: 0,
                        hovered_files: Vec::new(),
                        last_hovered_slice: None,
                        hovered_hub: false,
                        released_at: None,
                        active_job_ids: Vec::new(),
                        active_target_label: String::new(),
                        completed_at: None,
                    });
                    self.drag_watcher.set_overlay_open(true);
                }
                GlobalDragEvent::TabFlip => {
                    if let Some(ov) = &mut self.floating_overlay {
                        let count = self
                            .settings
                            .radial_wheel
                            .faces_for(ov.category)
                            .len()
                            .max(1);
                        ov.face_idx = (ov.face_idx + 1) % count;
                    }
                }
                GlobalDragEvent::EscapeCancel => {
                    self.floating_overlay = None;
                    self.drag_watcher.set_overlay_open(false);
                }
                GlobalDragEvent::MouseReleased => {
                    if let Some(ov) = &mut self.floating_overlay {
                        if ov.released_at.is_none() {
                            ov.released_at = Some(std::time::Instant::now());
                        }
                    }
                }
            }
        }
    }

    fn poll_tray_events(&mut self, ctx: &egui::Context) {
        for ev in self.tray.drain_events() {
            match ev {
                TrayEvent::OpenMain => {
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayEvent::OpenWheel => {
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    self.view = ActiveView::Wheel;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayEvent::OpenSettings => {
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    self.view = ActiveView::Settings;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
        }
    }

    fn poll_ipc_events(&mut self, ctx: &egui::Context) {
        for msg in self.single_instance.drain_incoming() {
            match msg.mode.as_str() {
                "convert" => {
                    if !msg.files.is_empty() {
                        let preset = msg
                            .preset_name
                            .as_deref()
                            .and_then(|name| {
                                self.settings
                                    .presets
                                    .iter()
                                    .find(|p| p.full_name.eq_ignore_ascii_case(name))
                                    .cloned()
                            })
                            .unwrap_or_else(|| self.current_preset());

                        self.donut_category = DonutProfileSelector::dominant_category(&msg.files);
                        self.manager
                            .enqueue_batch(msg.files, preset, self.settings.clone());
                        self.all_done_since = None;
                        self.view = ActiveView::Convert;

                        if !self.window_visible {
                            self.window_visible = true;
                            if self.auto_close_mode.is_none() {
                                self.auto_close_mode = Some(AutoCloseMode::HideToTray);
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                        }
                    }
                }
                "wheel" => {
                    if !msg.files.is_empty() {
                        self.donut_category = DonutProfileSelector::dominant_category(&msg.files);
                        self.pending_wheel_files.extend(msg.files);
                    }
                    self.view = ActiveView::Wheel;
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                "settings" => {
                    self.view = ActiveView::Settings;
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                "show" => {
                    self.window_visible = true;
                    self.auto_close_mode = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                _ => {}
            }
        }
    }

    fn render_floating_wheel_overlay(&mut self, ctx: &egui::Context, palette: &ThemePalette) {
        let Some(anchor) = self.floating_overlay.as_ref().map(|o| o.anchor_pos) else {
            return;
        };

        let lang = self.lang();
        let mut should_close = false;
        let mut enqueue_req: Option<(Vec<PathBuf>, ConversionPreset, String)> = None;

        // Compute live conversion progress for jobs started from this floating radial wheel
        let mut overlay_progress: Option<f32> = None;
        let mut overlay_status_title: Option<String> = None;
        let mut overlay_status_sub: Option<String> = None;

        if let Some(ov) = &mut self.floating_overlay {
            if !ov.active_job_ids.is_empty() {
                let snap = self.manager.snapshot_jobs();
                let tracked: Vec<_> = snap
                    .iter()
                    .filter(|j| ov.active_job_ids.iter().any(|id| id == &j.id))
                    .collect();

                if !tracked.is_empty() {
                    let total = tracked.len();
                    let done_cnt = tracked
                        .iter()
                        .filter(|j| {
                            matches!(
                                j.status,
                                JobStatus::Completed | JobStatus::Failed | JobStatus::Canceled
                            )
                        })
                        .count();
                    let sum_p: f32 = tracked.iter().map(|j| j.progress).sum();
                    let avg_p = (sum_p / total as f32).clamp(0.0, 1.0);
                    overlay_progress = Some(avg_p);

                    let pct_int = (avg_p * 100.0).round() as u32;
                    if done_cnt == total {
                        let any_fail = tracked.iter().any(|j| j.status == JobStatus::Failed);
                        overlay_status_title = Some(if any_fail {
                            "Error".to_string()
                        } else {
                            "100%".to_string()
                        });
                        overlay_status_sub = Some(format!("{done_cnt}/{total} {}", ov.active_target_label));
                        let finished_at = *ov
                            .completed_at
                            .get_or_insert_with(std::time::Instant::now);
                        if finished_at.elapsed() >= std::time::Duration::from_millis(900) {
                            should_close = true;
                        }
                    } else {
                        overlay_status_title = Some(format!("{pct_int}%"));
                        overlay_status_sub = Some(format!("{done_cnt}/{total} {}", ov.active_target_label));
                    }
                }
            } else if let Some(t) = ov.released_at {
                // Auto-close shortly after mouse release if Windows didn't deliver a file drop
                if t.elapsed() >= std::time::Duration::from_millis(220) {
                    should_close = true;
                }
            }
        }

        if !should_close {
            // Pure (0, 0, 0) maps to exact 0.0 in linear/sRGB/10-bit swapchains so AMD Radeon
            // spatial dithering (e.g. Radeon 860M) never creates speckled pixels around the wheel.
            let (cr, cg, cb) = (0u8, 0u8, 0u8);
            let chroma_bg = Color32::from_rgb(cr, cg, cb);

            let vp_id = egui::ViewportId::from_hash_of("allconvert_floating_radial_wheel");
            let builder = egui::ViewportBuilder::default()
                .with_title("AllConvert Radial Wheel")
                .with_inner_size([380.0, 380.0])
                .with_position(anchor)
                .with_decorations(false)
                .with_always_on_top()
                .with_active(false)
                .with_taskbar(false)
                .with_drag_and_drop(true);

            ctx.show_viewport_immediate(vp_id, builder, |v_ctx, _class| {
                GlobalDragWatcher::apply_layered_colorkey("AllConvert Radial Wheel", cr, cg, cb);
                v_ctx.style_mut(|s| {
                    s.visuals.panel_fill = chroma_bg;
                    s.visuals.window_fill = chroma_bg;
                    s.visuals.window_stroke = Stroke::NONE;
                });
                let v_ppp = v_ctx.pixels_per_point().max(0.5);

                // Inspect hovered files during OS drag to switch category dynamically
                let hovered_paths: Vec<PathBuf> = v_ctx.input(|i| {
                    i.raw
                        .hovered_files
                        .iter()
                        .filter_map(|f| f.path.clone())
                        .collect()
                });
                let dropped_paths: Vec<PathBuf> = v_ctx.input(|i| {
                    i.raw
                        .dropped_files
                        .iter()
                        .filter_map(|f| f.path.clone())
                        .collect()
                });

                if let Some(ov) = &mut self.floating_overlay {
                    if !hovered_paths.is_empty() {
                        ov.category = DonutProfileSelector::dominant_category(&hovered_paths);
                        ov.hovered_files = hovered_paths;
                    }
                }

                // Compute local pointer directly from global Win32 GetCursorPos (works during OLE drag!)
                let external_pointer = GlobalDragWatcher::cursor_screen_pos().map(|(sx, sy)| {
                    let outer_origin = v_ctx
                        .input(|i| i.viewport().outer_rect.map(|r| r.min))
                        .unwrap_or(anchor);
                    egui::pos2(
                        (sx as f32 / v_ppp) - outer_origin.x,
                        (sy as f32 / v_ppp) - outer_origin.y,
                    )
                });

                if v_ctx.input(|i| i.key_pressed(Key::Escape)) {
                    should_close = true;
                }

                egui::CentralPanel::default()
                    .frame(Frame::NONE.fill(chroma_bg))
                    .show(v_ctx, |ui| {
                        if let Some(ov) = &mut self.floating_overlay {
                            let faces = self.settings.radial_wheel.faces_for(ov.category);
                            let face_count = faces.len().max(1);
                            let face = &faces[ov.face_idx % face_count];

                            let center_title = if let Some(ref st) = overlay_status_title {
                                st.clone()
                            } else if ov.hovered_hub && ov.active_job_ids.is_empty() {
                                if lang == Lang::Vi {
                                    "Hủy".to_string()
                                } else {
                                    "Cancel".to_string()
                                }
                            } else if ov.hovered_files.is_empty() {
                                ov.category.badge_label().to_string()
                            } else {
                                let ext = ov.hovered_files[0]
                                    .extension()
                                    .map(|e| e.to_string_lossy().to_uppercase())
                                    .unwrap_or_else(|| ov.category.badge_label().to_string());
                                format!("{} {}", ov.hovered_files.len(), ext)
                            };
                            let center_sub = if let Some(ref sub) = overlay_status_sub {
                                sub.as_str()
                            } else if ov.hovered_hub && ov.active_job_ids.is_empty() {
                                if lang == Lang::Vi {
                                    "Thả để hủy"
                                } else {
                                    "Drop to cancel"
                                }
                            } else {
                                &face.title
                            };

                            let out = show_donut_wheel_ex(
                                ui,
                                palette,
                                face,
                                &center_title,
                                center_sub,
                                160.0,
                                overlay_progress,
                                external_pointer,
                            );

                            if ov.active_job_ids.is_empty() {
                                if out.wheel_flipped {
                                    ov.face_idx = (ov.face_idx + 1) % face_count;
                                }
                                // Always sync hovered slice (becomes None when entering center hub -> cancels drop!)
                                ov.last_hovered_slice = out.hovered_slice;
                                ov.hovered_hub = out.hovered_hub;
                            }

                            if let Some(clicked) = out.clicked_slice {
                                if !ov.hovered_files.is_empty() && ov.active_job_ids.is_empty() {
                                    enqueue_req = Some((
                                        ov.hovered_files.clone(),
                                        clicked.preset,
                                        clicked.label,
                                    ));
                                }
                            }
                        }
                    });

                // File dropped onto the floating radial wheel! Keep wheel open to display circular progress ring.
                if !dropped_paths.is_empty() {
                    if let Some(ov) = &self.floating_overlay {
                        if let Some(slice) = &ov.last_hovered_slice {
                            enqueue_req = Some((
                                dropped_paths,
                                slice.preset.clone(),
                                slice.label.clone(),
                            ));
                        } else {
                            should_close = true;
                        }
                    }
                }

                v_ctx.request_repaint_after(std::time::Duration::from_millis(25));
            });
        }

        if let Some((files, preset, label)) = enqueue_req {
            self.donut_category = DonutProfileSelector::dominant_category(&files);
            let ids = self
                .manager
                .enqueue_batch_returning_ids(files, preset, self.settings.clone());
            if let Some(ov) = &mut self.floating_overlay {
                ov.active_job_ids = ids;
                ov.active_target_label = label;
                ov.released_at = None;
                ov.completed_at = None;
            }
        }

        if should_close {
            self.floating_overlay = None;
            self.drag_watcher.set_overlay_open(false);
        }
    }
}

impl eframe::App for AllConvertApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.tray.shutdown();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _frame_guard = self.freeze_watchdog.frame_guard();
        if self.applied_dark_mode != Some(self.settings.dark_mode) {
            self.cached_palette = apply_theme(ctx, self.settings.dark_mode);
            self.applied_dark_mode = Some(self.settings.dark_mode);
        }
        let palette = self.cached_palette;

        // Sync Preset Studio -> Radial Wheel only when needed (Settings/Wheel/Overlay)
        if self.view == ActiveView::Settings
            || self.view == ActiveView::Wheel
            || self.floating_overlay.is_some()
        {
            self.settings
                .radial_wheel
                .sync_from_presets(&self.settings.presets);
        }
        self.handle_shortcuts(ctx);
        self.poll_dialog_results();
        self.handle_dropped_files(ctx);
        self.poll_ffmpeg_download();
        self.poll_update_events(ctx);
        self.poll_global_drag_events(ctx);
        self.poll_tray_events(ctx);
        self.poll_ipc_events(ctx);
        self.render_floating_wheel_overlay(ctx, &palette);

        // When minimized-to-tray mode is enabled, clicking X parks the window cleanly in System Tray
        // (off-screen + WS_EX_TOOLWINDOW) so global Ctrl+Drag Radial Wheel keeps working seamlessly!
        if ctx.input(|i| i.viewport().close_requested())
            && self.settings.start_minimized_to_tray
            && !self.allow_true_close
        {
            self.window_visible = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            tray::hide_main_window_to_tray_win32();
            GlobalDragWatcher::trim_working_set();
        }

        let jobs = self.manager.snapshot_jobs();
        let has_active = jobs
            .iter()
            .any(|j| matches!(j.status, JobStatus::Queued | JobStatus::Running));
        if has_active
            || self.is_downloading_ffmpeg
            || self.is_downloading_pdfium
            || self.is_downloading_update
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }

        // Auto-close CLI conversion popup once all queued jobs finish with 0 failures
        if let Some(close_mode) = self.auto_close_mode {
            if has_active {
                self.all_done_since = None;
            } else if !jobs.is_empty() {
                let any_failed = jobs.iter().any(|j| j.status == JobStatus::Failed);
                if any_failed {
                    // Keep popup visible so the user can inspect the error or retry
                    self.auto_close_mode = None;
                    self.all_done_since = None;
                } else {
                    let done_at = *self
                        .all_done_since
                        .get_or_insert_with(std::time::Instant::now);
                    if done_at.elapsed() >= std::time::Duration::from_millis(1200) {
                        match close_mode {
                            AutoCloseMode::ExitApp => {
                                self.allow_true_close = true;
                                self.tray.shutdown();
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            AutoCloseMode::HideToTray => {
                                self.auto_close_mode = None;
                                self.all_done_since = None;
                                self.window_visible = false;
                                tray::hide_main_window_to_tray_win32();
                                GlobalDragWatcher::trim_working_set();
                            }
                        }
                    } else {
                        ctx.request_repaint_after(std::time::Duration::from_millis(120));
                    }
                }
            }
        }

        // Trim unused startup/idle heap pages while keeping the OpenGL context 100% alive
        let is_bg = ctx.input(|i| {
            i.viewport().minimized.unwrap_or(false) || !i.viewport().focused.unwrap_or(true)
        });
        if !has_active && self.floating_overlay.is_none() {
            if !self.startup_trimmed && self.started_at.elapsed() >= std::time::Duration::from_millis(700) {
                self.startup_trimmed = true;
                self.last_mem_trim = std::time::Instant::now();
                GlobalDragWatcher::trim_working_set();
            } else if is_bg
                && (!self.was_background
                    || self.last_mem_trim.elapsed() >= std::time::Duration::from_secs(15))
            {
                self.last_mem_trim = std::time::Instant::now();
                GlobalDragWatcher::trim_working_set();
            } else if !self.startup_trimmed {
                ctx.request_repaint_after(std::time::Duration::from_millis(350));
            }
        }
        self.was_background = is_bg;

        // Top Navigation Header
        egui::TopBottomPanel::top("top_header")
            .frame(
                Frame::new()
                    .fill(palette.card_bg)
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0_f32, palette.border_light)),
            )
            .show(ctx, |ui| {
                self.render_header(ui, &palette);
            });

        // Main Content
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(palette.surface_bg)
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| match self.view {
                ActiveView::Convert => self.render_convert_view(ui, &palette, &jobs),
                ActiveView::Wheel => self.render_wheel_view(ui, &palette, &jobs),
                ActiveView::Settings => self.render_settings_view(ui, &palette, &jobs),
                ActiveView::Help => self.render_help_view(ui, &palette),
            });

        self.render_update_modal(ctx, &palette);
        self.render_update_completed_modal(ctx, &palette);
    }
}

impl AllConvertApp {
    fn render_header(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let lang = self.lang();
        ui.horizontal(|ui| {
            // Navigation tabs
            for (v, key) in [
                (ActiveView::Convert, "nav.convert"),
                (ActiveView::Wheel, "nav.wheel"),
                (ActiveView::Settings, "nav.settings"),
                (ActiveView::Help, "nav.help"),
            ] {
                let selected = self.view == v;
                let btn = egui::Button::new(
                    RichText::new(tr(lang, key))
                        .size(13.0)
                        .color(if selected {
                            Color32::WHITE
                        } else {
                            palette.text_secondary
                        }),
                )
                .fill(if selected {
                    palette.primary
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if selected {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0_f32, palette.border_light)
                });
                if ui.add(btn).clicked() {
                    self.view = v;
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Theme toggle
                let theme_label = if self.settings.dark_mode {
                    tr(lang, "btn.light_mode")
                } else {
                    tr(lang, "btn.dark_mode")
                };
                if ui.button(theme_label).clicked() {
                    self.settings.dark_mode = !self.settings.dark_mode;
                    let _ = SettingsStore::save(&self.settings);
                }

                // Quick Language toggle
                let lang_label = if lang == Lang::Vi { "VI" } else { "EN" };
                if ui.button(lang_label).clicked() {
                    self.settings.language = if lang == Lang::Vi {
                        "en-US".to_string()
                    } else {
                        "vi-VN".to_string()
                    };
                    let _ = SettingsStore::save(&self.settings);
                }
            });
        });
    }

    fn render_convert_view(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        jobs: &[allconvert_core::models::ConversionJob],
    ) {
        let lang = self.lang();
        if self.selected_preset_idx >= self.settings.presets.len() {
            self.selected_preset_idx = 0;
        }

        // Live FFmpeg / PDFium download progress banners (with instant Cancel button)
        if self.is_downloading_ffmpeg {
            let (pct, label) = self.ffmpeg_progress_label(lang);
            let mut cancel_clicked = false;
            Frame::new()
                .fill(palette.primary_soft)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, palette.primary))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(label)
                                .size(12.5)
                                .strong()
                                .color(palette.primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn.cancel_download"))
                                    .size(12.0)
                                    .strong()
                                    .color(palette.danger),
                            )
                            .fill(palette.danger_soft)
                            .stroke(Stroke::new(1.0_f32, palette.danger));
                            if ui.add(cancel_btn).clicked() {
                                cancel_clicked = true;
                            }
                            ui.add(
                                egui::ProgressBar::new(pct)
                                    .desired_height(16.0)
                                    .show_percentage()
                                    .fill(palette.primary),
                            );
                        });
                    });
                });
            if cancel_clicked {
                self.cancel_ffmpeg_download();
            }
            ui.add_space(8.0);
        }

        if self.is_downloading_pdfium {
            let (pct, label) = self.pdfium_progress_label(lang);
            let mut cancel_clicked = false;
            Frame::new()
                .fill(palette.primary_soft)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, palette.primary))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(label)
                                .size(12.5)
                                .strong()
                                .color(palette.primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn.cancel_download"))
                                    .size(12.0)
                                    .strong()
                                    .color(palette.danger),
                            )
                            .fill(palette.danger_soft)
                            .stroke(Stroke::new(1.0_f32, palette.danger));
                            if ui.add(cancel_btn).clicked() {
                                cancel_clicked = true;
                            }
                            ui.add(
                                egui::ProgressBar::new(pct)
                                    .desired_height(16.0)
                                    .show_percentage()
                                    .fill(palette.primary),
                            );
                        });
                    });
                });
            if cancel_clicked {
                self.cancel_pdfium_download();
            }
            ui.add_space(8.0);
        }

        // 1. Quick Convert Action Card
        Frame::new()
            .fill(palette.card_bg)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, palette.border_light))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "label.target_preset"))
                            .size(13.0)
                            .strong()
                            .color(palette.text_secondary),
                    );

                    let current_name = self.settings.presets[self.selected_preset_idx]
                        .full_name
                        .clone();
                    let current_out = self.settings.presets[self.selected_preset_idx]
                        .output_type
                        .display_name();

                    ComboBox::from_id_salt("main_preset_combo")
                        .width(290.0)
                        .selected_text(format!("[{current_out}]  {current_name}"))
                        .show_ui(ui, |ui| {
                            for (idx, p) in self.settings.presets.iter().enumerate() {
                                let label =
                                    format!("[{}]  {}", p.output_type.display_name(), p.full_name);
                                if ui
                                    .selectable_label(self.selected_preset_idx == idx, label)
                                    .clicked()
                                {
                                    self.selected_preset_idx = idx;
                                }
                            }
                        });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Single Primary CTA on Convert screen
                        let primary_btn = egui::Button::new(
                            RichText::new(tr(lang, "btn.add_files"))
                                .size(13.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(palette.primary)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(124.0, 34.0));

                        if ui.add(primary_btn).clicked() {
                            let preset = self.current_preset();
                            self.pick_and_enqueue_files(ui.ctx(), preset);
                        }

                        let has_active = jobs
                            .iter()
                            .any(|j| matches!(j.status, JobStatus::Queued | JobStatus::Running));
                        if has_active {
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn.cancel_all")).color(palette.danger),
                            )
                            .fill(palette.danger_soft)
                            .stroke(Stroke::new(1.0_f32, palette.danger));
                            if ui.add(cancel_btn).clicked() {
                                self.manager.cancel_all();
                            }
                        }
                    });
                });
            });

        ui.add_space(10.0);

        // 2. Inline PDF Resize & Compress Amber Toolbar (only when PDF target is selected)
        if self.settings.presets[self.selected_preset_idx].output_type == OutputType::Pdf {
            Frame::new()
                .fill(palette.accent_banner_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.accent_banner_border))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    let preset = &mut self.settings.presets[self.selected_preset_idx];
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "label.pdf_bar_title"))
                                .strong()
                                .color(palette.accent_banner_fg),
                        );
                        ui.separator();

                        ui.label(tr(lang, "label.page_size"));
                        ComboBox::from_id_salt("inline_pdf_size")
                            .width(155.0)
                            .selected_text(tr_pdf_size(lang, preset.pdf_page_size_mode))
                            .show_ui(ui, |ui| {
                                for &m in PdfPageSizeMode::ALL {
                                    ui.selectable_value(
                                        &mut preset.pdf_page_size_mode,
                                        m,
                                        tr_pdf_size(lang, m),
                                    );
                                }
                            });

                        ui.label(tr(lang, "label.orientation"));
                        ComboBox::from_id_salt("inline_pdf_ori")
                            .width(120.0)
                            .selected_text(tr_pdf_orientation(lang, preset.pdf_orientation))
                            .show_ui(ui, |ui| {
                                for &o in PdfPageOrientation::ALL {
                                    ui.selectable_value(
                                        &mut preset.pdf_orientation,
                                        o,
                                        tr_pdf_orientation(lang, o),
                                    );
                                }
                            });

                        if preset.pdf_page_size_mode == PdfPageSizeMode::ScalePercent {
                            ui.label(tr(lang, "label.scale_pct"));
                            ui.add(
                                egui::DragValue::new(&mut preset.pdf_scale_percent)
                                    .range(10.0..=300.0)
                                    .speed(1.0)
                                    .suffix("%"),
                            );
                        } else if preset.pdf_page_size_mode == PdfPageSizeMode::CustomMm {
                            ui.label(tr(lang, "label.width_mm"));
                            ui.add(
                                egui::DragValue::new(&mut preset.pdf_custom_width_mm)
                                    .range(30.0..=1200.0)
                                    .speed(1.0),
                            );
                            ui.label(tr(lang, "label.height_mm"));
                            ui.add(
                                egui::DragValue::new(&mut preset.pdf_custom_height_mm)
                                    .range(30.0..=1200.0)
                                    .speed(1.0),
                            );
                        }

                        ui.checkbox(
                            &mut preset.pdf_compress_images,
                            tr(lang, "label.compress_images"),
                        );
                        if preset.pdf_compress_images {
                            ui.label(tr(lang, "label.quality"));
                            ui.add(
                                egui::Slider::new(&mut preset.pdf_image_quality, 30..=95)
                                    .show_value(true),
                            );
                        }
                    });
                });
            ui.add_space(10.0);
        }

        // 3. Split Body: Left = Embedded Radial Donut Wheel, Right = Conversion Queue
        ui.columns(2, |cols| {
            // Left: Embedded Interactive Donut Wheel Card
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        for (cat, label) in [
                            (FileCategory::Image, "IMG"),
                            (FileCategory::Document, "PDF"),
                            (FileCategory::Video, "VID"),
                            (FileCategory::Audio, "AUD"),
                        ] {
                            let active = self.donut_category == cat;
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .size(11.5)
                                    .strong()
                                    .color(if active {
                                        Color32::WHITE
                                    } else {
                                        palette.text_secondary
                                    }),
                            )
                            .fill(if active {
                                palette.category_badge(cat)
                            } else {
                                palette.subtle_bg
                            })
                            .stroke(Stroke::NONE);
                            if ui.add(btn).clicked() {
                                self.donut_category = cat;
                                self.donut_face_idx = 0;
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let face_count = self
                                .settings
                                .radial_wheel
                                .faces_for(self.donut_category)
                                .len()
                                .max(1);
                            let cur_f = self.donut_face_idx % face_count;
                            if ui
                                .small_button(format!("Face {}/{}", cur_f + 1, face_count))
                                .clicked()
                            {
                                self.donut_face_idx = (cur_f + 1) % face_count;
                            }
                        });
                    });

                    ui.add_space(4.0);
                    let faces = self
                        .settings
                        .radial_wheel
                        .faces_for(self.donut_category)
                        .to_vec();
                    let face_count = faces.len().max(1);
                    let face = &faces[self.donut_face_idx % face_count];

                    let avg_progress = if jobs.is_empty() {
                        None
                    } else {
                        let sum: f32 = jobs.iter().map(|j| j.progress).sum();
                        Some(sum / jobs.len() as f32)
                    };

                    // Track OS drag cursor live on the embedded Radial Wheel (identical to Ctrl+Drag!)
                    let is_os_dragging = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
                    let external_pointer = if is_os_dragging {
                        let ppp = ui.ctx().pixels_per_point().max(0.5);
                        let inner_origin = ui
                            .ctx()
                            .input(|i| i.viewport().inner_rect.map(|r| r.min));
                        match (GlobalDragWatcher::cursor_screen_pos(), inner_origin) {
                            (Some((sx, sy)), Some(orig)) => Some(egui::pos2(
                                (sx as f32 / ppp) - orig.x,
                                (sy as f32 / ppp) - orig.y,
                            )),
                            _ => None,
                        }
                    } else {
                        None
                    };

                    let center_title = if is_os_dragging && self.home_wheel_hovered_hub {
                        if lang == Lang::Vi {
                            "Hủy".to_string()
                        } else {
                            "Cancel".to_string()
                        }
                    } else if !self.home_drag_hover_files.is_empty() {
                        let ext = self.home_drag_hover_files[0]
                            .extension()
                            .map(|e| e.to_string_lossy().to_uppercase())
                            .unwrap_or_else(|| self.donut_category.badge_label().to_string());
                        format!("{} {}", self.home_drag_hover_files.len(), ext)
                    } else {
                        self.donut_category.badge_label().to_string()
                    };
                    let center_sub = if is_os_dragging && self.home_wheel_hovered_hub {
                        if lang == Lang::Vi {
                            "Thả để hủy"
                        } else {
                            "Drop to cancel"
                        }
                    } else {
                        &face.title
                    };

                    ui.vertical_centered(|ui| {
                        let out = show_donut_wheel_ex(
                            ui,
                            palette,
                            face,
                            &center_title,
                            center_sub,
                            132.0,
                            if is_os_dragging { None } else { avg_progress },
                            external_pointer,
                        );
                        self.home_wheel_hovered_slice = out.hovered_slice;
                        self.home_wheel_hovered_hub = out.hovered_hub;
                        if out.wheel_flipped {
                            self.donut_face_idx = (self.donut_face_idx + 1) % face_count;
                        }
                        if let Some(slice) = out.clicked_slice {
                            self.pick_and_enqueue_files(ui.ctx(), slice.preset);
                        }
                        ui.label(
                            RichText::new(tr(lang, "label.drop_hint"))
                                .size(12.0)
                                .color(palette.text_muted),
                        );
                        ui.label(
                            RichText::new(tr(lang, "donut.flip_hint"))
                                .size(11.0)
                                .color(palette.text_muted),
                        );
                    });
                });

            // Right: Conversion Queue Card
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[1], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ({})",
                                tr(lang, "label.queue_title"),
                                jobs.len()
                            ))
                            .size(14.5)
                            .strong()
                            .color(palette.text_primary),
                        );

                        // Keep selection set in sync with existing non-running jobs
                        let valid_ids: HashSet<&str> = jobs
                            .iter()
                            .filter(|j| j.status != JobStatus::Running)
                            .map(|j| j.id.as_str())
                            .collect();
                        self.selected_job_ids
                            .retain(|id| valid_ids.contains(id.as_str()));

                        let selectable_count = valid_ids.len();
                        let selected_count = self.selected_job_ids.len();

                        if selectable_count > 0 {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if selected_count > 0 {
                                    let del_btn = egui::Button::new(
                                        RichText::new(format!(
                                            "{} ({})",
                                            tr(lang, "btn.delete_selected"),
                                            selected_count
                                        ))
                                        .size(12.0)
                                        .color(palette.danger),
                                    )
                                    .fill(palette.danger_soft)
                                    .stroke(Stroke::new(1.0_f32, palette.danger));
                                    if ui.add(del_btn).clicked()
                                        || ui.input(|i| i.key_pressed(Key::Delete))
                                    {
                                        self.manager.remove_jobs(&self.selected_job_ids);
                                        self.selected_job_ids.clear();
                                    }
                                }

                                let all_selected =
                                    selected_count == selectable_count && selectable_count > 0;
                                let sel_label = if all_selected {
                                    tr(lang, "btn.deselect_all")
                                } else {
                                    tr(lang, "btn.select_all")
                                };
                                if ui.small_button(sel_label).clicked() {
                                    if all_selected {
                                        self.selected_job_ids.clear();
                                    } else {
                                        self.selected_job_ids = jobs
                                            .iter()
                                            .filter(|j| j.status != JobStatus::Running)
                                            .map(|j| j.id.clone())
                                            .collect();
                                    }
                                }
                            });
                        }
                    });
                    ui.separator();

                    if jobs.is_empty() {
                        ui.add_space(48.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "label.queue_empty"))
                                    .size(13.0)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr(lang, "label.drop_subhint"))
                                    .size(11.5)
                                    .color(palette.text_muted),
                            );
                        });
                    } else {
                        ScrollArea::vertical()
                            .id_salt("queue_list_scroll")
                            .auto_shrink([false, false])
                            .max_height(330.0)
                            .show(ui, |ui| {
                            for job in jobs.iter().rev() {
                                self.render_job_row(ui, palette, job);
                                ui.add_space(6.0);
                            }
                        });
                    }
                });
        });
    }

    fn render_job_row(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        job: &allconvert_core::models::ConversionJob,
    ) {
        let lang = self.lang();
        let can_select = job.status != JobStatus::Running;
        let mut is_selected = self.selected_job_ids.contains(&job.id);
        let row_stroke = if is_selected {
            Stroke::new(1.5_f32, palette.primary)
        } else {
            Stroke::new(1.0_f32, palette.border_light)
        };
        let row_bg = if is_selected {
            palette.primary_soft
        } else {
            palette.subtle_bg
        };

        Frame::new()
            .fill(row_bg)
            .corner_radius(CornerRadius::same(8))
            .stroke(row_stroke)
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(can_select, |ui| {
                        if ui.checkbox(&mut is_selected, "").changed() {
                            if is_selected {
                                self.selected_job_ids.insert(job.id.clone());
                            } else {
                                self.selected_job_ids.remove(&job.id);
                            }
                        }
                    });

                    // Format category badge
                    let cat_color = palette.category_badge(job.preset.output_type.category());
                    Frame::new()
                        .fill(cat_color)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(job.preset.output_type.display_name())
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                        });

                    ui.vertical(|ui| {
                        let col_w = ui.available_width().max(120.0);
                        ui.set_width(col_w);

                        let fname = job
                            .input_path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();

                        // Top row: pin status badge on the right, truncate long filename with "..." on the left
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (st_key, st_fg, st_bg) = match job.status {
                                JobStatus::Queued => {
                                    ("status.queued", palette.text_muted, palette.card_bg)
                                }
                                JobStatus::Running => {
                                    ("status.running", palette.primary, palette.primary_soft)
                                }
                                JobStatus::Completed => {
                                    ("status.completed", palette.success, palette.success_soft)
                                }
                                JobStatus::Failed => {
                                    ("status.failed", palette.danger, palette.danger_soft)
                                }
                                JobStatus::Canceled => {
                                    ("status.canceled", palette.warning, palette.warning_soft)
                                }
                            };
                            Frame::new()
                                .fill(st_bg)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(tr(lang, st_key))
                                            .size(11.0)
                                            .strong()
                                            .color(st_fg),
                                    );
                                });

                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&fname)
                                            .size(13.0)
                                            .strong()
                                            .color(palette.text_primary),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&fname);
                            });
                        });

                        let bar_color = match job.status {
                            JobStatus::Failed => palette.danger,
                            JobStatus::Completed => palette.success,
                            _ => palette.primary,
                        };
                        ui.add(
                            egui::ProgressBar::new(job.progress)
                                .desired_width(col_w)
                                .desired_height(6.0)
                                .fill(bar_color),
                        );

                        // Bottom row: pin action buttons on the right, truncate metadata with "..." on the left
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if can_select {
                                let rm_btn = egui::Button::new(
                                    RichText::new(tr(lang, "btn.remove_item"))
                                        .size(11.0)
                                        .color(palette.danger),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0_f32, palette.border_light));
                                if ui.add(rm_btn).clicked() {
                                    self.selected_job_ids.remove(&job.id);
                                    self.manager.remove_job(&job.id);
                                }
                            }
                            if job.status == JobStatus::Completed {
                                if ui.small_button(tr(lang, "btn.open_folder")).clicked() {
                                    WindowsIntegration::open_folder_and_select(&job.output_path);
                                }
                            } else if matches!(
                                job.status,
                                JobStatus::Failed | JobStatus::Canceled
                            ) && ui.small_button(tr(lang, "btn.retry")).clicked()
                            {
                                self.manager.retry_job(&job.id, self.settings.clone());
                            }

                            let meta = if job.status == JobStatus::Completed {
                                format!(
                                    "{} • {} -> {} ({} ms)",
                                    job.preset.short_name(),
                                    format_bytes(job.input_bytes),
                                    format_bytes(job.output_bytes),
                                    job.elapsed_ms
                                )
                            } else {
                                format!(
                                    "{} • {}",
                                    job.preset.short_name(),
                                    format_bytes(job.input_bytes)
                                )
                            };
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&meta)
                                            .size(11.5)
                                            .color(palette.text_muted),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(&meta);
                            });
                        });

                        if let Some(err) = &job.error_message {
                            ui.label(RichText::new(err).size(11.5).color(palette.danger));
                        }
                    });
                });
            });
    }

    fn render_wheel_view(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        jobs: &[allconvert_core::models::ConversionJob],
    ) {
        let lang = self.lang();

        let faces = self
            .settings
            .radial_wheel
            .faces_for(self.donut_category)
            .to_vec();
        let face_count = faces.len().max(1);
        let face = &faces[self.donut_face_idx % face_count];

        let center_title = if self.pending_wheel_files.is_empty() {
            self.donut_category.badge_label().to_string()
        } else {
            format!(
                "{} {}",
                self.pending_wheel_files.len(),
                self.donut_category.badge_label()
            )
        };

        let avg_progress = if jobs.is_empty() {
            None
        } else {
            Some(jobs.iter().map(|j| j.progress).sum::<f32>() / jobs.len() as f32)
        };

        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (cat, label) in [
                    (FileCategory::Image, "IMG"),
                    (FileCategory::Document, "PDF"),
                    (FileCategory::Video, "VID"),
                    (FileCategory::Audio, "AUD"),
                ] {
                    if ui
                        .selectable_label(self.donut_category == cat, label)
                        .clicked()
                    {
                        self.donut_category = cat;
                        self.donut_face_idx = 0;
                    }
                }
            });

            let out = show_donut_wheel_ex(
                ui,
                palette,
                face,
                &center_title,
                &face.title,
                172.0,
                avg_progress,
                None,
            );
            if out.wheel_flipped {
                self.donut_face_idx = (self.donut_face_idx + 1) % face_count;
            }

            if let Some(slice) = out.clicked_slice {
                if !self.pending_wheel_files.is_empty() {
                    let files = std::mem::take(&mut self.pending_wheel_files);
                    self.manager
                        .enqueue_batch(files, slice.preset, self.settings.clone());
                    self.view = ActiveView::Convert;
                } else {
                    self.pick_and_enqueue_files(ui.ctx(), slice.preset);
                    self.view = ActiveView::Convert;
                }
            }

            ui.add_space(6.0);
            ui.label(
                RichText::new(tr(lang, "donut.esc_hint"))
                    .size(12.5)
                    .color(palette.text_secondary),
            );
            ui.label(
                RichText::new(tr(lang, "donut.flip_hint"))
                    .size(11.5)
                    .color(palette.text_muted),
            );
        });
    }

    fn render_settings_view(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        jobs: &[allconvert_core::models::ConversionJob],
    ) {
        let lang = self.lang();
        ui.horizontal(|ui| {
            if ui
                .selectable_label(
                    self.settings_tab == SettingsTab::General,
                    tr(lang, "settings.tab_general"),
                )
                .clicked()
            {
                self.settings_tab = SettingsTab::General;
            }
            if ui
                .selectable_label(
                    self.settings_tab == SettingsTab::Presets,
                    tr(lang, "settings.tab_presets"),
                )
                .clicked()
            {
                self.settings_tab = SettingsTab::Presets;
            }
            if ui
                .selectable_label(
                    self.settings_tab == SettingsTab::RadialWheel,
                    tr(lang, "settings.tab_wheel"),
                )
                .clicked()
            {
                self.settings_tab = SettingsTab::RadialWheel;
            }
            if ui
                .selectable_label(
                    self.settings_tab == SettingsTab::Diagnostics,
                    tr(lang, "nav.diagnostics"),
                )
                .clicked()
            {
                self.settings_tab = SettingsTab::Diagnostics;
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Single Primary CTA on Settings view
                let save_btn = egui::Button::new(
                    RichText::new(tr(lang, "btn.save"))
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(palette.primary)
                .stroke(Stroke::NONE);
                if ui.add(save_btn).clicked() {
                    let _ = WindowsIntegration::set_start_with_windows(
                        self.settings.start_with_windows,
                    );
                    match SettingsStore::save(&self.settings) {
                        Ok(()) => {
                            self.toast_message = Some((tr(lang, "msg.saved").to_string(), false));
                        }
                        Err(e) => {
                            self.toast_message = Some((e, true));
                        }
                    }
                }
            });
        });

        ui.separator();

        if let Some((msg, is_err)) = &self.toast_message {
            let (fg, bg) = if *is_err {
                (palette.danger, palette.danger_soft)
            } else {
                (palette.success, palette.success_soft)
            };
            Frame::new()
                .fill(bg)
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.label(RichText::new(msg).color(fg).size(12.5));
                });
            ui.add_space(6.0);
        }

        match self.settings_tab {
            SettingsTab::General => self.render_settings_general(ui, palette, jobs),
            SettingsTab::Presets => self.render_settings_presets(ui, palette),
            SettingsTab::RadialWheel => self.render_settings_radial_wheel(ui, palette),
            SettingsTab::Diagnostics => self.render_diagnostics_view(ui, palette),
        }
    }

    fn render_settings_general(
        &mut self,
        ui: &mut Ui,
        palette: &ThemePalette,
        jobs: &[allconvert_core::models::ConversionJob],
    ) {
        let lang = self.lang();
        ScrollArea::vertical().show(ui, |ui| {
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    egui::Grid::new("general_grid")
                        .num_columns(2)
                        .spacing([20.0, 12.0])
                        .show(ui, |ui| {
                            ui.label(tr(lang, "settings.language"));
                            ComboBox::from_id_salt("lang_combo")
                                .selected_text(if self.settings.language == "en-US" {
                                    "English (en-US)"
                                } else {
                                    "Tiếng Việt (vi-VN)"
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.settings.language,
                                        "vi-VN".to_string(),
                                        "Tiếng Việt (vi-VN)",
                                    );
                                    ui.selectable_value(
                                        &mut self.settings.language,
                                        "en-US".to_string(),
                                        "English (en-US)",
                                    );
                                });
                            ui.end_row();

                            ui.label(tr(lang, "settings.theme"));
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut self.settings.dark_mode,
                                    false,
                                    tr(lang, "btn.light_mode"),
                                );
                                ui.selectable_value(
                                    &mut self.settings.dark_mode,
                                    true,
                                    tr(lang, "btn.dark_mode"),
                                );
                            });
                            ui.end_row();

                            ui.label(tr(lang, "settings.max_jobs"));
                            ui.add(egui::Slider::new(
                                &mut self.settings.max_parallel_jobs,
                                1..=16,
                            ));
                            ui.end_row();

                            ui.label(tr(lang, "settings.hw_accel"));
                            ComboBox::from_id_salt("hw_combo")
                                .selected_text(tr_hw_accel(
                                    lang,
                                    self.settings.hardware_acceleration,
                                ))
                                .show_ui(ui, |ui| {
                                    for &hw in HardwareAccelerationMode::ALL {
                                        ui.selectable_value(
                                            &mut self.settings.hardware_acceleration,
                                            hw,
                                            tr_hw_accel(lang, hw),
                                        );
                                    }
                                });
                            ui.end_row();

                            ui.label(tr(lang, "settings.post_action"));
                            ComboBox::from_id_salt("post_action_combo")
                                .selected_text(tr_post_action(
                                    lang,
                                    self.settings.default_post_action,
                                ))
                                .show_ui(ui, |ui| {
                                    for &act in InputPostConversionAction::ALL {
                                        ui.selectable_value(
                                            &mut self.settings.default_post_action,
                                            act,
                                            tr_post_action(lang, act),
                                        );
                                    }
                                });
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    if ui
                        .checkbox(
                            &mut self.settings.start_with_windows,
                            tr(lang, "settings.start_windows"),
                        )
                        .changed()
                    {
                        let _ = WindowsIntegration::set_start_with_windows(
                            self.settings.start_with_windows,
                        );
                    }
                    ui.checkbox(
                        &mut self.settings.start_minimized_to_tray,
                        tr(lang, "settings.start_minimized_tray"),
                    );
                    if ui
                        .checkbox(
                            &mut self.settings.enable_ctrl_drag_wheel,
                            tr(lang, "settings.ctrl_drag"),
                        )
                        .changed()
                    {
                        self.drag_watcher
                            .set_enabled(self.settings.enable_ctrl_drag_wheel);
                    }
                    ui.checkbox(
                        &mut self.settings.auto_check_updates,
                        tr(lang, "update.auto_check"),
                    );
                });

            ui.add_space(12.0);

            // Software Updates (GitHub Releases) Card
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(tr(lang, "update.section_title"))
                            .strong()
                            .size(14.5)
                            .color(palette.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                tr(lang, "update.current_ver"),
                                updater::CURRENT_VERSION
                            ))
                            .size(12.5)
                            .color(palette.text_secondary),
                        );
                        ui.add_space(12.0);
                        let check_btn = egui::Button::new(
                            RichText::new(if self.is_checking_update {
                                tr(lang, "update.checking")
                            } else {
                                tr(lang, "update.btn_check")
                            })
                            .size(12.5)
                            .strong()
                            .color(palette.text_primary),
                        )
                        .fill(palette.subtle_bg)
                        .stroke(Stroke::new(1.0_f32, palette.border_strong))
                        .min_size(Vec2::new(0.0, 30.0));
                        if ui
                            .add_enabled(!self.is_checking_update && !self.is_downloading_update, check_btn)
                            .clicked()
                        {
                            self.start_update_check(ui.ctx().clone(), true);
                        }
                    });
                    if let Some((msg, is_err)) = &self.update_status_msg {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(msg)
                                .size(12.0)
                                .color(if *is_err {
                                    palette.danger
                                } else {
                                    palette.primary
                                }),
                        );
                    }
                });

            ui.add_space(12.0);

            // Windows Explorer Right-Click Context Menu Integration Card
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    let ctx_installed = WindowsIntegration::is_context_menu_installed();
                    ui.label(
                        RichText::new(tr(lang, "settings.ctx_title"))
                            .strong()
                            .size(14.5)
                            .color(palette.text_primary),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(tr(lang, "settings.ctx_desc"))
                            .size(12.0)
                            .color(palette.text_muted),
                    );
                    ui.add_space(10.0);

                    // Status banner pill
                    let (st_bg, st_border, st_fg, st_key) = if ctx_installed {
                        (
                            palette.primary_soft,
                            palette.border_light,
                            palette.primary,
                            "settings.ctx_active",
                        )
                    } else {
                        (
                            palette.subtle_bg,
                            palette.border_light,
                            palette.text_muted,
                            "settings.ctx_inactive",
                        )
                    };
                    Frame::new()
                        .fill(st_bg)
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, st_border))
                        .inner_margin(Margin::symmetric(12, 9))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(tr(lang, st_key)).size(12.5).strong().color(st_fg));
                        });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        let reg_btn = egui::Button::new(
                            RichText::new(tr(lang, "btn.install_ctx"))
                                .size(12.5)
                                .strong()
                                .color(palette.text_primary),
                        )
                        .fill(palette.subtle_bg)
                        .stroke(Stroke::new(1.0_f32, palette.border_strong))
                        .min_size(Vec2::new(0.0, 34.0));
                        if ui.add(reg_btn).clicked() {
                            match WindowsIntegration::install_context_menu(&self.settings.presets) {
                                Ok(()) => {
                                    self.toast_message =
                                        Some((tr(lang, "msg.ctx_installed").to_string(), false));
                                }
                                Err(e) => self.toast_message = Some((e, true)),
                            }
                        }

                        let unreg_btn = egui::Button::new(
                            RichText::new(tr(lang, "btn.uninstall_ctx"))
                                .size(12.5)
                                .strong()
                                .color(palette.danger),
                        )
                        .fill(palette.danger_soft)
                        .stroke(Stroke::new(1.0_f32, palette.danger))
                        .min_size(Vec2::new(0.0, 34.0));
                        if ui.add_enabled(ctx_installed, unreg_btn).clicked() {
                            let _ = WindowsIntegration::uninstall_context_menu();
                            self.toast_message =
                                Some((tr(lang, "msg.ctx_uninstalled").to_string(), false));
                        }
                    });
                });

            ui.add_space(12.0);

            // External Tools & Engine Status Card
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(tr(lang, "settings.windows_integration"))
                            .strong()
                            .size(14.5),
                    );
                    ui.add_space(8.0);

                    let ffmpeg_path = FfmpegEngine::find_ffmpeg(&self.settings.custom_ffmpeg_path);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(lang, "settings.ffmpeg_status"));
                        match ffmpeg_path {
                            Some(p) => {
                                ui.label(
                                    RichText::new(format!(
                                        "{} ({})",
                                        tr(lang, "msg.ffmpeg_ready"),
                                        p.display()
                                    ))
                                    .color(palette.success),
                                );
                            }
                            None => {
                                if !self.is_downloading_ffmpeg {
                                    ui.label(
                                        RichText::new(tr(lang, "msg.ffmpeg_missing"))
                                            .color(palette.warning),
                                    );
                                }
                            }
                        }
                    });

                    ui.checkbox(
                        &mut self.settings.auto_download_ffmpeg,
                        tr(lang, "settings.auto_dl_ffmpeg"),
                    );

                    if self.is_downloading_ffmpeg {
                        let (pct, label) = self.ffmpeg_progress_label(lang);
                        let mut cancel_ff = false;
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(label)
                                        .size(12.5)
                                        .color(palette.primary),
                                );
                                ui.add(
                                    egui::ProgressBar::new(pct)
                                        .desired_width(280.0)
                                        .desired_height(16.0)
                                        .show_percentage()
                                        .fill(palette.primary),
                                );
                            });
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn.cancel_download"))
                                    .size(12.0)
                                    .strong()
                                    .color(palette.danger),
                            )
                            .fill(palette.danger_soft)
                            .stroke(Stroke::new(1.0_f32, palette.danger));
                            if ui.add(cancel_btn).clicked() {
                                cancel_ff = true;
                            }
                        });
                        if cancel_ff {
                            self.cancel_ffmpeg_download();
                        }
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr(lang, "btn.download_ffmpeg")).clicked() {
                                let ctx_clone = ui.ctx().clone();
                                self.start_ffmpeg_download(ctx_clone);
                            }
                            if ui.button(tr(lang, "btn.browse_ffmpeg")).clicked() {
                                self.spawn_browse_ffmpeg_dialog(ui.ctx());
                            }
                            if ui.button(tr(lang, "btn.open_tools_folder")).clicked() {
                                self.open_tools_folder();
                            }
                        });
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);

                    let pdfium_path =
                        PdfEngine::find_pdfium_dll_with_custom(&self.settings.custom_pdfium_path);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(lang, "settings.pdfium_status"));
                        match pdfium_path {
                            Some(p) => {
                                ui.label(
                                    RichText::new(format!(
                                        "{} ({})",
                                        tr(lang, "msg.pdfium_ready"),
                                        p.display()
                                    ))
                                    .color(palette.success),
                                );
                            }
                            None => {
                                if !self.is_downloading_pdfium {
                                    ui.label(
                                        RichText::new(tr(lang, "msg.pdfium_missing"))
                                            .color(palette.warning),
                                    );
                                }
                            }
                        }
                    });

                    ui.checkbox(
                        &mut self.settings.auto_download_pdfium,
                        tr(lang, "settings.auto_dl_pdfium"),
                    );

                    if self.is_downloading_pdfium {
                        let (pct, label) = self.pdfium_progress_label(lang);
                        let mut cancel_pdf = false;
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(label)
                                        .size(12.5)
                                        .color(palette.primary),
                                );
                                ui.add(
                                    egui::ProgressBar::new(pct)
                                        .desired_width(280.0)
                                        .desired_height(16.0)
                                        .show_percentage()
                                        .fill(palette.primary),
                                );
                            });
                            let cancel_btn = egui::Button::new(
                                RichText::new(tr(lang, "btn.cancel_download"))
                                    .size(12.0)
                                    .strong()
                                    .color(palette.danger),
                            )
                            .fill(palette.danger_soft)
                            .stroke(Stroke::new(1.0_f32, palette.danger));
                            if ui.add(cancel_btn).clicked() {
                                cancel_pdf = true;
                            }
                        });
                        if cancel_pdf {
                            self.cancel_pdfium_download();
                        }
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr(lang, "btn.download_pdfium")).clicked() {
                                let ctx_clone = ui.ctx().clone();
                                self.start_pdfium_download(ctx_clone);
                            }
                            if ui.button(tr(lang, "btn.browse_pdfium")).clicked() {
                                self.spawn_browse_pdfium_dialog(ui.ctx());
                            }
                            if ui.button(tr(lang, "btn.open_tools_folder")).clicked() {
                                self.open_tools_folder();
                            }
                        });
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    self.render_engine_status(ui, palette, jobs);
                });
        });
    }

    fn render_settings_presets(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let lang = self.lang();
        if self.editing_preset_idx >= self.settings.presets.len() {
            self.editing_preset_idx = 0;
        }

        ui.columns(2, |cols| {
            // Left: Preset List + Toolbar
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[0], |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr(lang, "btn.new_preset")).clicked() {
                            self.settings.presets.push(ConversionPreset::default());
                            self.editing_preset_idx = self.settings.presets.len() - 1;
                        }
                        if ui.button(tr(lang, "btn.duplicate")).clicked() {
                            let mut dup = self.settings.presets[self.editing_preset_idx].clone();
                            dup.id = uuid::Uuid::new_v4().to_string();
                            dup.full_name.push_str(" (Copy)");
                            dup.is_starred = false;
                            self.settings.presets.push(dup);
                            self.editing_preset_idx = self.settings.presets.len() - 1;
                        }
                        let current_starred =
                            self.settings.presets[self.editing_preset_idx].is_starred;
                        let star_label = if current_starred {
                            tr(lang, "btn.unstar")
                        } else {
                            tr(lang, "btn.star")
                        };
                        if ui.button(star_label).clicked() {
                            self.settings.presets[self.editing_preset_idx].is_starred =
                                !current_starred;
                            let _ = SettingsStore::save(&self.settings);
                        }
                        if self.settings.presets.len() > 1 {
                            let del_resp = ui
                                .add_enabled(
                                    !current_starred,
                                    egui::Button::new(tr(lang, "btn.delete")),
                                )
                                .on_disabled_hover_text(tr(lang, "msg.preset_starred_locked"));
                            if del_resp.clicked() && !current_starred {
                                self.settings.presets.remove(self.editing_preset_idx);
                                self.editing_preset_idx = self
                                    .editing_preset_idx
                                    .min(self.settings.presets.len() - 1);
                            }
                        }
                        if ui.button(tr(lang, "btn.export")).clicked() {
                            self.spawn_export_presets_dialog(ui.ctx());
                        }
                        if ui.button(tr(lang, "btn.import")).clicked() {
                            self.spawn_import_presets_dialog(ui.ctx());
                        }
                    });
                    ui.separator();

                    ScrollArea::vertical()
                        .id_salt("preset_list_scroll")
                        .auto_shrink([false, false])
                        .max_height(380.0)
                        .show(ui, |ui| {
                            let mut toggle_star_idx: Option<usize> = None;
                            for (idx, p) in self.settings.presets.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let (star_rect, star_resp) = ui.allocate_exact_size(
                                        Vec2::splat(20.0),
                                        egui::Sense::click(),
                                    );
                                    paint_star_icon(
                                        ui.painter(),
                                        star_rect.center(),
                                        7.5,
                                        p.is_starred,
                                        Color32::from_rgb(0xF5, 0x9E, 0x0B),
                                        palette.text_muted,
                                    );
                                    if star_resp
                                        .on_hover_text(if p.is_starred {
                                            tr(lang, "btn.unstar")
                                        } else {
                                            tr(lang, "btn.star")
                                        })
                                        .clicked()
                                    {
                                        toggle_star_idx = Some(idx);
                                    }

                                    let label = format!(
                                        "[{}]  {}",
                                        p.output_type.display_name(),
                                        p.full_name
                                    );
                                    if ui
                                        .selectable_label(self.editing_preset_idx == idx, label)
                                        .clicked()
                                    {
                                        self.editing_preset_idx = idx;
                                    }
                                });
                            }
                            if let Some(idx) = toggle_star_idx {
                                self.settings.presets[idx].is_starred =
                                    !self.settings.presets[idx].is_starred;
                                let _ = SettingsStore::save(&self.settings);
                            }
                        });
                });

            // Right: Selected Preset Editor
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[1], |ui| {
                    let preset = &mut self.settings.presets[self.editing_preset_idx];
                    if self.last_edited_preset_id != preset.id {
                        self.last_edited_preset_id = preset.id.clone();
                        self.input_exts_buffer = preset.input_types.join(", ");
                    }

                    ScrollArea::vertical()
                        .id_salt("preset_editor_scroll")
                        .auto_shrink([false, false])
                        .max_height(420.0)
                        .show(ui, |ui| {
                        ui.label(tr(lang, "settings.preset_name"));
                        ui.text_edit_singleline(&mut preset.full_name);

                        ui.add_space(6.0);
                        ui.label(tr(lang, "settings.output_format"));
                        ComboBox::from_id_salt("edit_out_fmt")
                            .selected_text(preset.output_type.display_name())
                            .show_ui(ui, |ui| {
                                for &ot in OutputType::ALL {
                                    ui.selectable_value(
                                        &mut preset.output_type,
                                        ot,
                                        ot.display_name(),
                                    );
                                }
                            });

                        ui.add_space(6.0);
                        ui.label(tr(lang, "settings.input_exts"));
                        if ui.text_edit_singleline(&mut self.input_exts_buffer).changed() {
                            preset.input_types = self
                                .input_exts_buffer
                                .split(',')
                                .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
                                .filter(|s| !s.is_empty())
                                .collect();
                        }

                        ui.add_space(6.0);
                        ui.label(tr(lang, "settings.template"));
                        ui.text_edit_singleline(&mut preset.output_file_name_template);
                        let preview = OutputPathTemplateEngine::resolve(
                            &preset.output_file_name_template,
                            Path::new(r"C:\Users\Demo\Docs\sample.jpg"),
                            preset.output_type.extension(),
                            1,
                            3,
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                tr(lang, "settings.template_preview"),
                                preview.display()
                            ))
                            .monospace()
                            .size(11.0)
                            .color(palette.text_muted),
                        );

                        ui.add_space(8.0);
                        ui.separator();

                        match preset.output_type.category() {
                            FileCategory::Image => {
                                ui.label(tr(lang, "label.quality"));
                                ui.add(egui::Slider::new(&mut preset.quality, 10..=100));
                                ui.label(tr(lang, "settings.image_scale"));
                                ui.add(egui::Slider::new(&mut preset.scale_percent, 10.0..=300.0));
                                ui.label(tr(lang, "settings.rotation"));
                                ui.horizontal(|ui| {
                                    for deg in [0, 90, 180, 270] {
                                        ui.selectable_value(
                                            &mut preset.rotation_degrees,
                                            deg,
                                            format!("{deg}°"),
                                        );
                                    }
                                });
                            }
                            FileCategory::Document => {
                                ui.label(tr(lang, "label.page_size"));
                                ComboBox::from_id_salt("edit_pdf_size")
                                    .selected_text(tr_pdf_size(lang, preset.pdf_page_size_mode))
                                    .show_ui(ui, |ui| {
                                        for &m in PdfPageSizeMode::ALL {
                                            ui.selectable_value(
                                                &mut preset.pdf_page_size_mode,
                                                m,
                                                tr_pdf_size(lang, m),
                                            );
                                        }
                                    });
                                ui.label(tr(lang, "label.fit_mode"));
                                ComboBox::from_id_salt("edit_pdf_fit")
                                    .selected_text(tr_pdf_fit(lang, preset.pdf_fit_mode))
                                    .show_ui(ui, |ui| {
                                        for &f in PdfFitMode::ALL {
                                            ui.selectable_value(
                                                &mut preset.pdf_fit_mode,
                                                f,
                                                tr_pdf_fit(lang, f),
                                            );
                                        }
                                    });
                                ui.checkbox(
                                    &mut preset.pdf_compress_images,
                                    tr(lang, "label.compress_images"),
                                );
                                ui.label(tr(lang, "label.quality"));
                                ui.add(egui::Slider::new(&mut preset.pdf_image_quality, 30..=95));
                            }
                            FileCategory::Audio => {
                                ui.label(tr(lang, "settings.audio_bitrate"));
                                ui.add(egui::Slider::new(
                                    &mut preset.audio_bitrate_kbps,
                                    64..=320,
                                ));
                                ui.label(tr(lang, "settings.audio_speed"));
                                ui.add(egui::Slider::new(&mut preset.audio_speed, 0.5..=2.0));
                            }
                            FileCategory::Video => {
                                ui.label(tr(lang, "settings.video_crf"));
                                ui.add(egui::Slider::new(&mut preset.video_crf, 14..=36));
                                ui.label(tr(lang, "settings.image_scale"));
                                ui.add(egui::Slider::new(&mut preset.scale_percent, 25.0..=200.0));
                                ui.label(tr(lang, "settings.custom_ffmpeg"));
                                ui.text_edit_singleline(&mut preset.custom_ffmpeg_args);
                            }
                        }
                    });
                });
        });
    }

    fn render_settings_radial_wheel(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let lang = self.lang();

        // Top controls: Category & Face management
        Frame::new()
            .fill(palette.card_bg)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, palette.border_light))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "wheel.category"))
                            .strong()
                            .color(palette.text_secondary),
                    );
                    for (cat, label) in [
                        (FileCategory::Image, "IMG"),
                        (FileCategory::Document, "PDF"),
                        (FileCategory::Video, "VID"),
                        (FileCategory::Audio, "AUD"),
                    ] {
                        let active = self.wheel_edit_cat == cat;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(12.0)
                                .strong()
                                .color(if active {
                                    Color32::WHITE
                                } else {
                                    palette.text_secondary
                                }),
                        )
                        .fill(if active {
                            palette.category_badge(cat)
                        } else {
                            palette.subtle_bg
                        })
                        .stroke(Stroke::NONE);
                        if ui.add(btn).clicked() {
                            self.wheel_edit_cat = cat;
                            self.wheel_edit_face = 0;
                            self.wheel_edit_slice = 0;
                        }
                    }

                    ui.separator();
                    ui.label(
                        RichText::new(tr(lang, "wheel.faces"))
                            .strong()
                            .color(palette.text_secondary),
                    );

                    let faces_len = self
                        .settings
                        .radial_wheel
                        .faces_for(self.wheel_edit_cat)
                        .len();
                    if faces_len == 0 {
                        self.settings
                            .radial_wheel
                            .faces_for_mut(self.wheel_edit_cat)
                            .push(DonutFace::default());
                    }
                    let faces_len = self
                        .settings
                        .radial_wheel
                        .faces_for(self.wheel_edit_cat)
                        .len();
                    if self.wheel_edit_face >= faces_len {
                        self.wheel_edit_face = faces_len - 1;
                    }

                    for idx in 0..faces_len {
                        if ui
                            .selectable_label(self.wheel_edit_face == idx, format!("Face {}", idx + 1))
                            .clicked()
                        {
                            self.wheel_edit_face = idx;
                            self.wheel_edit_slice = 0;
                        }
                    }

                    if faces_len < 6 && ui.button(tr(lang, "wheel.add_face")).clicked() {
                        let new_num = faces_len + 1;
                        let nf = DonutFace {
                            title: format!("Face {new_num}"),
                            ..Default::default()
                        };
                        self.settings
                            .radial_wheel
                            .faces_for_mut(self.wheel_edit_cat)
                            .push(nf);
                        self.wheel_edit_face = faces_len;
                        self.wheel_edit_slice = 0;
                    }

                    if faces_len > 1 && ui.button(tr(lang, "wheel.delete_face")).clicked() {
                        self.settings
                            .radial_wheel
                            .faces_for_mut(self.wheel_edit_cat)
                            .remove(self.wheel_edit_face);
                        self.wheel_edit_face = self.wheel_edit_face.saturating_sub(1);
                        self.wheel_edit_slice = 0;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(tr(lang, "wheel.reset_category")).clicked() {
                            self.settings.radial_wheel.reset_category(self.wheel_edit_cat);
                            self.wheel_edit_face = 0;
                            self.wheel_edit_slice = 0;
                        }
                    });
                });
            });

        ui.add_space(10.0);

        let presets_snapshot = self.settings.presets.clone();
        let cat = self.wheel_edit_cat;
        let face_idx = self.wheel_edit_face;
        let mut edited_linked_slice: Option<DonutSlice> = None;

        ui.columns(2, |cols| {
            // Left column: Face title, Slice list & Slice property editor
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[0], |ui| {
                    let faces = self.settings.radial_wheel.faces_for_mut(cat);
                    let face = &mut faces[face_idx];

                    ScrollArea::vertical()
                        .id_salt("wheel_customizer_scroll")
                        .auto_shrink([false, false])
                        .max_height(390.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(tr(lang, "wheel.face_title"));
                                ui.text_edit_singleline(&mut face.title);
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} ({})",
                                        tr(lang, "wheel.slices"),
                                        face.slices.len()
                                    ))
                                    .strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if face.slices.len() < 12
                                        && ui.small_button(tr(lang, "wheel.add_slice")).clicked()
                                    {
                                        face.slices.push(DonutSlice::default());
                                        self.wheel_edit_slice = face.slices.len() - 1;
                                    }
                                });
                            });
                            ui.separator();

                            let mut move_up: Option<usize> = None;
                            let mut move_down: Option<usize> = None;
                            let mut remove_idx: Option<usize> = None;
                            let total_slices = face.slices.len();

                            for (idx, sl) in face.slices.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let text = if sl.subtitle.is_empty() {
                                        format!("{}. {}  [{}]", idx + 1, sl.label, sl.output_type.display_name())
                                    } else {
                                        format!(
                                            "{}. {} ({})  [{}]",
                                            idx + 1,
                                            sl.label,
                                            sl.subtitle,
                                            sl.output_type.display_name()
                                        )
                                    };
                                    if ui
                                        .selectable_label(self.wheel_edit_slice == idx, text)
                                        .clicked()
                                    {
                                        self.wheel_edit_slice = idx;
                                    }

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if total_slices > 2 && ui.small_button("X").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                        if idx + 1 < total_slices && ui.small_button("v").clicked() {
                                            move_down = Some(idx);
                                        }
                                        if idx > 0 && ui.small_button("^").clicked() {
                                            move_up = Some(idx);
                                        }
                                    });
                                });
                            }

                            if let Some(i) = move_up {
                                face.slices.swap(i, i - 1);
                                self.wheel_edit_slice = i - 1;
                            } else if let Some(i) = move_down {
                                face.slices.swap(i, i + 1);
                                self.wheel_edit_slice = i + 1;
                            } else if let Some(i) = remove_idx {
                                face.slices.remove(i);
                                self.wheel_edit_slice =
                                    self.wheel_edit_slice.min(face.slices.len().saturating_sub(1));
                            }

                            if self.wheel_edit_slice >= face.slices.len() {
                                self.wheel_edit_slice = face.slices.len().saturating_sub(1);
                            }

                            if let Some(sl) = face.slices.get_mut(self.wheel_edit_slice) {
                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(4.0);

                                // Quick assign from existing Preset
                                ui.horizontal(|ui| {
                                    ui.label(tr(lang, "wheel.pick_preset"));
                                    ComboBox::from_id_salt("wheel_assign_preset")
                                        .width(200.0)
                                        .selected_text(sl.preset.short_name())
                                        .show_ui(ui, |ui| {
                                            for p in &presets_snapshot {
                                                let lbl = format!(
                                                    "[{}] {}",
                                                    p.output_type.display_name(),
                                                    p.full_name
                                                );
                                                if ui.selectable_label(false, lbl).clicked() {
                                                    sl.linked_preset_id = Some(p.id.clone());
                                                    sl.output_type = p.output_type;
                                                    sl.label =
                                                        p.output_type.display_name().to_string();
                                                    sl.subtitle = p.short_name().to_string();
                                                    sl.preset = p.clone();
                                                }
                                            }
                                        });
                                    if sl.linked_preset_id.is_some() {
                                        ui.label(
                                            RichText::new("Live Sync")
                                                .size(11.0)
                                                .strong()
                                                .color(palette.success),
                                        );
                                        if ui.small_button("Unlink").clicked() {
                                            sl.linked_preset_id = None;
                                        }
                                    }
                                });

                                ui.add_space(6.0);
                                egui::Grid::new("slice_edit_grid")
                                    .num_columns(2)
                                    .spacing([12.0, 8.0])
                                    .show(ui, |ui| {
                                        ui.label(tr(lang, "wheel.slice_label"));
                                        ui.text_edit_singleline(&mut sl.label);
                                        ui.end_row();

                                        ui.label(tr(lang, "wheel.slice_sub"));
                                        ui.text_edit_singleline(&mut sl.subtitle);
                                        ui.end_row();

                                        ui.label(tr(lang, "settings.output_format"));
                                        ComboBox::from_id_salt("wheel_slice_fmt")
                                            .selected_text(sl.output_type.display_name())
                                            .show_ui(ui, |ui| {
                                                for &ot in OutputType::ALL {
                                                    if ui
                                                        .selectable_value(
                                                            &mut sl.output_type,
                                                            ot,
                                                            ot.display_name(),
                                                        )
                                                        .changed()
                                                    {
                                                        sl.preset.output_type = ot;
                                                        sl.label = ot.display_name().to_string();
                                                    }
                                                }
                                            });
                                        ui.end_row();

                                        if sl.output_type == OutputType::Pdf {
                                            ui.label(tr(lang, "label.page_size"));
                                            ComboBox::from_id_salt("wheel_slice_pdf_sz")
                                                .selected_text(tr_pdf_size(
                                                    lang,
                                                    sl.preset.pdf_page_size_mode,
                                                ))
                                                .show_ui(ui, |ui| {
                                                    for &m in PdfPageSizeMode::ALL {
                                                        ui.selectable_value(
                                                            &mut sl.preset.pdf_page_size_mode,
                                                            m,
                                                            tr_pdf_size(lang, m),
                                                        );
                                                    }
                                                });
                                            ui.end_row();

                                            ui.label(tr(lang, "label.compress_images"));
                                            ui.checkbox(&mut sl.preset.pdf_compress_images, "");
                                            ui.end_row();
                                        } else if sl.output_type.category() == FileCategory::Image {
                                            ui.label(tr(lang, "label.quality"));
                                            ui.add(egui::Slider::new(&mut sl.preset.quality, 10..=100));
                                            ui.end_row();

                                            ui.label(tr(lang, "settings.image_scale"));
                                            ui.add(egui::Slider::new(
                                                &mut sl.preset.scale_percent,
                                                10.0..=200.0,
                                            ));
                                            ui.end_row();
                                        } else if sl.output_type.category() == FileCategory::Audio {
                                            ui.label(tr(lang, "settings.audio_bitrate"));
                                            ui.add(egui::Slider::new(
                                                &mut sl.preset.audio_bitrate_kbps,
                                                64..=320,
                                            ));
                                            ui.end_row();
                                        } else if sl.output_type.category() == FileCategory::Video {
                                            ui.label(tr(lang, "settings.video_crf"));
                                            ui.add(egui::Slider::new(
                                                &mut sl.preset.video_crf,
                                                14..=36,
                                            ));
                                            ui.end_row();
                                        }
                                    });

                                if sl.linked_preset_id.is_some() {
                                    edited_linked_slice = Some(sl.clone());
                                }
                            }
                        });
                });

            // Right column: Interactive Live Donut Wheel Preview
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(12))
                .show(&mut cols[1], |ui| {
                    let faces = self.settings.radial_wheel.faces_for(cat);
                    let face_count = faces.len().max(1);
                    let preview_face = faces[face_idx % face_count].clone();

                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(tr(lang, "wheel.live_preview"))
                                .size(13.0)
                                .strong()
                                .color(palette.text_secondary),
                        );
                        ui.add_space(6.0);

                        let out = show_donut_wheel_ex(
                            ui,
                            palette,
                            &preview_face,
                            &format!("Face {}/{}", (face_idx % face_count) + 1, face_count),
                            &preview_face.title,
                            148.0,
                            None,
                            None,
                        );

                        if let Some(idx) = out.clicked_idx {
                            self.wheel_edit_slice = idx;
                        }
                        if out.wheel_flipped {
                            self.wheel_edit_face = (self.wheel_edit_face + 1) % face_count;
                            self.wheel_edit_slice = 0;
                        }
                    });
                });
        });

        if let Some(sl) = edited_linked_slice {
            RadialWheelConfig::sync_slice_to_presets(&sl, &mut self.settings.presets);
        }
    }

    fn render_diagnostics_view(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let lang = self.lang();
        let logs = self.manager.get_logs();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr(lang, "diag.title"))
                    .size(15.0)
                    .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let report_btn = egui::Button::new(
                    RichText::new(tr(lang, "diag.report_github"))
                        .color(Color32::WHITE)
                        .strong(),
                )
                .fill(palette.danger)
                .stroke(Stroke::NONE);
                if ui.add(report_btn).clicked() {
                    let recent: String = logs
                        .iter()
                        .rev()
                        .take(25)
                        .rev()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n");
                    let detail = if recent.is_empty() {
                        "Manual diagnostic report submitted from Settings -> Diagnostics.".to_string()
                    } else {
                        recent
                    };
                    let code = issue_reporter::open_github_issue(
                        "REPORT",
                        "User Diagnostic Issue Report",
                        &detail,
                    );
                    self.manager
                        .log(format!("Opened GitHub Issue reporter with code {code}."));
                }
                if ui.button(tr(lang, "diag.clear")).clicked() {
                    self.manager.clear_logs();
                }
                if ui.button(tr(lang, "diag.copy")).clicked() {
                    ui.ctx().copy_text(logs.join("\n"));
                }
            });
        });
        ui.add_space(8.0);
        Frame::new()
            .fill(palette.card_bg)
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, palette.border_light))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    for line in &logs {
                        ui.label(RichText::new(line).monospace().size(12.0));
                    }
                });
            });
    }

    fn render_help_view(&self, ui: &mut Ui, palette: &ThemePalette) {
        let lang = self.lang();
        ScrollArea::vertical().show(ui, |ui| {
            Frame::new()
                .fill(palette.card_bg)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, palette.border_light))
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(tr(lang, "help.shortcuts"))
                            .size(15.0)
                            .strong()
                            .color(palette.text_primary),
                    );
                    ui.add_space(6.0);
                    for (k, desc_key) in [
                        ("Ctrl + O", "help.sc.open"),
                        ("Ctrl + Space", "help.sc.wheel"),
                        ("Ctrl + Drag", "help.sc.ctrl_drag"),
                        ("Tab / Mouse Wheel", "help.sc.flip"),
                        ("Delete", "help.sc.delete"),
                        ("F2", "help.sc.settings"),
                        ("Ctrl + L", "help.sc.logs"),
                        ("Esc", "help.sc.esc"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(k).monospace().strong().color(palette.primary));
                            ui.label(
                                RichText::new(format!("— {}", tr(lang, desc_key)))
                                    .color(palette.text_secondary),
                            );
                        });
                    }

                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(tr(lang, "help.templates"))
                            .size(15.0)
                            .strong()
                            .color(palette.text_primary),
                    );
                    ui.add_space(6.0);
                    for (tok, desc_key) in [
                        ("(p)", "help.tpl.p"),
                        ("(p:d), (p:p), (p:v), (p:m)", "help.tpl.pk"),
                        ("(f) / (F)", "help.tpl.f"),
                        ("(o) / (O)", "help.tpl.o"),
                        ("(i) / (I)", "help.tpl.i"),
                        ("(d0), (d1)", "help.tpl.d"),
                        ("(n:i) / (n:c)", "help.tpl.n"),
                        ("(d:yyyyMMdd)", "help.tpl.date"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tok)
                                    .monospace()
                                    .strong()
                                    .color(palette.accent_banner_fg),
                            );
                            ui.label(
                                RichText::new(format!("— {}", tr(lang, desc_key)))
                                    .color(palette.text_secondary),
                            );
                        });
                    }
                });
        });
    }

    fn render_engine_status(
        &self,
        ui: &mut Ui,
        palette: &ThemePalette,
        jobs: &[allconvert_core::models::ConversionJob],
    ) {
        let done = jobs
            .iter()
            .filter(|j| j.status == JobStatus::Completed)
            .count();
        let failed = jobs
            .iter()
            .filter(|j| j.status == JobStatus::Failed)
            .count();
        let running = jobs
            .iter()
            .filter(|j| matches!(j.status, JobStatus::Running | JobStatus::Queued))
            .count();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Rust Native Engine {}  •  Workers: {}  •  Active: {}  •  Done: {}  •  Errors: {}",
                    updater::CURRENT_VERSION,
                    self.settings.max_parallel_jobs,
                    running,
                    done,
                    failed
                ))
                .size(11.5)
                .color(palette.text_muted),
            );
        });
    }
}

fn paint_star_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    outer_r: f32,
    filled: bool,
    star_color: Color32,
    outline_color: Color32,
) {
    let inner_r = outer_r * 0.44;
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        pts.push(egui::pos2(
            center.x + angle.cos() * r,
            center.y + angle.sin() * r,
        ));
    }
    if filled {
        for i in 0..10 {
            let next = (i + 1) % 10;
            painter.add(egui::Shape::convex_polygon(
                vec![center, pts[i], pts[next]],
                star_color,
                Stroke::NONE,
            ));
        }
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0_f32, star_color)));
    } else {
        painter.add(egui::Shape::closed_line(
            pts,
            Stroke::new(1.2_f32, outline_color),
        ));
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.1} {}", UNITS[idx])
    }
}
