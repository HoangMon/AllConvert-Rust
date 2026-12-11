use allconvert_core::engines::ffmpeg_engine::FfmpegEngine;
use allconvert_core::engines::pdf_engine::PdfEngine;
use allconvert_core::settings::SettingsStore;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const GITHUB_ISSUES_NEW_URL: &str = "https://github.com/HoangMon/AllConvert-Rust/issues/new";

#[derive(Debug, Clone)]
pub struct MachineSpecs {
    pub app_version: String,
    pub os_name: String,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub ram_total_gb: f64,
    pub ram_avail_gb: f64,
    pub gpu_name: String,
    pub gpu_driver: String,
    pub ffmpeg_ready: bool,
    pub pdfium_ready: bool,
}

impl MachineSpecs {
    pub fn collect() -> Self {
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let (os_name, cpu_name, gpu_name, gpu_driver) = read_windows_registry_specs();
        let (ram_total_gb, ram_avail_gb) = read_windows_memory_gb();

        Self {
            app_version: format!("AllConvert-Rust v{} (x86_64-windows)", env!("CARGO_PKG_VERSION")),
            os_name,
            cpu_name,
            cpu_cores,
            ram_total_gb,
            ram_avail_gb,
            gpu_name,
            gpu_driver,
            ffmpeg_ready: FfmpegEngine::find_ffmpeg("").is_some(),
            pdfium_ready: PdfEngine::find_pdfium_dll().is_some(),
        }
    }

    pub fn format_markdown(&self) -> String {
        format!(
            "- **App:** {}\n\
             - **OS:** {}\n\
             - **CPU:** {} ({} logical cores)\n\
             - **RAM:** {:.1} GB total ({:.1} GB available)\n\
             - **GPU / Driver:** {} ({})\n\
             - **Tools:** FFmpeg={}, PDFium={}",
            self.app_version,
            self.os_name,
            self.cpu_name,
            self.cpu_cores,
            self.ram_total_gb,
            self.ram_avail_gb,
            self.gpu_name,
            self.gpu_driver,
            if self.ffmpeg_ready { "Ready" } else { "Missing" },
            if self.pdfium_ready { "Ready" } else { "Missing" },
        )
    }
}

/// Generates a deterministic, searchable issue code such as `AC-CRASH-7F3A1C`.
pub fn generate_issue_code(category: &str, detail: &str) -> String {
    let mut hasher = DefaultHasher::new();
    category.hash(&mut hasher);
    detail.hash(&mut hasher);
    let h = hasher.finish();
    format!("AC-{}-{:06X}", category.to_uppercase(), (h & 0xFF_FFFF))
}

/// Builds a pre-filled GitHub New Issue URL containing the Issue Code, client machine specs,
/// and the full contents of `crash.log` directly in the Issue description.
pub fn build_github_issue_url(
    issue_code: &str,
    category: &str,
    summary: &str,
    crash_log_content: &str,
    specs: &MachineSpecs,
) -> String {
    let title = format!("[{issue_code}] {summary}");
    // Keep total encoded URL safely under Windows & browser URL length limits (~8 KB)
    let trimmed_log: String = crash_log_content.chars().take(2400).collect();

    let body = format!(
        "### Issue Code\n`{issue_code}` (`{category}`)\n\n\
         ### Client System Specs\n{}\n\n\
         ### Diagnostic Log (`crash.log`)\n```text\n{}\n```\n\n\
         ### Steps to Reproduce (Optional)\n1. ...\n",
        specs.format_markdown(),
        trimmed_log.trim()
    );

    let label = match category {
        "FREEZE" => "bug,freeze",
        "GFX" => "bug,graphics",
        "CRASH" => "bug,crash",
        _ => "bug",
    };

    format!(
        "{GITHUB_ISSUES_NEW_URL}?title={}&labels={}&body={}",
        url_encode(&title),
        url_encode(label),
        url_encode(&body)
    )
}

/// Persists crash/freeze report locally to `%LOCALAPPDATA%\AllConvertRust\crash.log`
/// and returns `(file_path, full_log_content)`.
pub fn write_crash_log(
    issue_code: &str,
    category: &str,
    details: &str,
    specs: &MachineSpecs,
) -> (std::path::PathBuf, String) {
    let log_path = SettingsStore::app_data_dir().join("crash.log");
    if let Some(p) = log_path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let content = format!(
        "Issue Code: {issue_code}\nCategory: {category}\n\nSystem Specs:\n{}\n\nDetails:\n{details}\n",
        specs.format_markdown()
    );
    let _ = std::fs::write(&log_path, &content);
    let saved = std::fs::read_to_string(&log_path).unwrap_or(content);
    (log_path, saved)
}

/// Opens the pre-filled GitHub Issue URL in the user's default browser with the contents
/// of `crash.log` automatically filled into the Issue description.
pub fn open_github_issue(category: &str, summary: &str, details: &str) -> String {
    let specs = MachineSpecs::collect();
    let code = generate_issue_code(category, details);
    let (_log_path, log_content) = write_crash_log(&code, category, details, &specs);
    let url = build_github_issue_url(&code, category, summary, &log_content, &specs);
    open_url(&url);
    code
}

/// Shows a native Windows Yes/No dialog with the Issue Code; if user clicks Yes,
/// opens the GitHub Issue page with `crash.log` content and client specs already filled in.
pub fn prompt_and_report_issue(category: &str, title: &str, summary: &str, details: &str) {
    let specs = MachineSpecs::collect();
    let code = generate_issue_code(category, details);
    let (log_path, log_content) = write_crash_log(&code, category, details, &specs);
    let url = build_github_issue_url(&code, category, summary, &log_content, &specs);

    let short_err: String = details.chars().take(420).collect();
    let prompt_msg = format!(
        "Issue Code: {code}\n\n{short_err}\n\n\
         Tệp log đã lưu tại: {}\n\
         Bạn có muốn mở trang GitHub Issues đã tự động điền sẵn nội dung crash.log và thông số máy không?",
        log_path.display()
    );

    if show_yes_no_error_dialog(title, &prompt_msg) {
        open_url(&url);
    }
}

/// Lightweight UI-thread freeze watchdog.
/// Tracks when `AllConvertApp::update()` starts and finishes; if a single frame hangs for
/// `> 10 seconds` (deadlock/freeze), automatically triggers the GitHub Issue reporter.
pub struct FreezeWatchdog {
    in_frame_since_ms: Arc<AtomicU64>,
    reported: Arc<AtomicBool>,
}

impl FreezeWatchdog {
    pub fn start() -> Self {
        let in_frame_since_ms = Arc::new(AtomicU64::new(0));
        let reported = Arc::new(AtomicBool::new(false));

        let w_since = in_frame_since_ms.clone();
        let w_reported = reported.clone();

        std::thread::spawn(move || {
            const FREEZE_THRESHOLD_MS: u64 = 10_000;
            loop {
                std::thread::sleep(Duration::from_secs(2));
                let since = w_since.load(Ordering::Relaxed);
                if since == 0 {
                    continue;
                }
                let now = now_epoch_ms();
                if now.saturating_sub(since) >= FREEZE_THRESHOLD_MS
                    && !w_reported.swap(true, Ordering::SeqCst)
                {
                    let detail = format!(
                        "UI main thread unresponsive for {} ms (possible deadlock or GPU stall).",
                        now.saturating_sub(since)
                    );
                    prompt_and_report_issue(
                        "FREEZE",
                        "AllConvert Rust - App Unresponsive",
                        "UI Freeze / Hang Detected",
                        &detail,
                    );
                }
            }
        });

        Self {
            in_frame_since_ms,
            reported,
        }
    }

    pub fn begin_frame(&self) {
        self.in_frame_since_ms
            .store(now_epoch_ms(), Ordering::Relaxed);
    }

    pub fn end_frame(&self) {
        self.in_frame_since_ms.store(0, Ordering::Relaxed);
        self.reported.store(false, Ordering::Relaxed);
    }

    /// RAII guard that arms the watchdog for the current frame and guarantees `end_frame()`
    /// runs even on early returns (holds cloned `Arc` handles so it never borrows `&self`).
    pub fn frame_guard(&self) -> FreezeFrameGuard {
        self.begin_frame();
        FreezeFrameGuard {
            in_frame_since_ms: self.in_frame_since_ms.clone(),
            reported: self.reported.clone(),
        }
    }
}

pub struct FreezeFrameGuard {
    in_frame_since_ms: Arc<AtomicU64>,
    reported: Arc<AtomicBool>,
}

impl Drop for FreezeFrameGuard {
    fn drop(&mut self) {
        self.in_frame_since_ms.store(0, Ordering::Relaxed);
        self.reported.store(false, Ordering::Relaxed);
    }
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let mut verb: Vec<u16> = OsStr::new("open").encode_wide().collect();
        verb.push(0);
        let mut wide_url: Vec<u16> = OsStr::new(url).encode_wide().collect();
        wide_url.push(0);

        // Native ShellExecuteW passes `&` and `%XX` URL-encoded query parameters verbatim
        // without cmd.exe splitting on `&` or expanding `%` variables.
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                wide_url.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
}

fn show_yes_no_error_dialog(title: &str, message: &str) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, IDYES, MB_ICONERROR, MB_YESNO,
        };
        let mut t: Vec<u16> = OsStr::new(title).encode_wide().collect();
        t.push(0);
        let mut m: Vec<u16> = OsStr::new(message).encode_wide().collect();
        m.push(0);
        let res = unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                m.as_ptr(),
                t.as_ptr(),
                MB_YESNO | MB_ICONERROR,
            )
        };
        return res == IDYES;
    }
    #[cfg(not(windows))]
    {
        let _ = (title, message);
        false
    }
}

fn read_windows_registry_specs() -> (String, String, String, String) {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

        let os_name = hklm
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .ok()
            .map(|k| {
                let prod: String = k.get_value("ProductName").unwrap_or_else(|_| "Windows".into());
                let ver: String = k.get_value("DisplayVersion").unwrap_or_default();
                let build: String = k.get_value("CurrentBuildNumber").unwrap_or_default();
                format!("{prod} {ver} (Build {build})").trim().to_string()
            })
            .unwrap_or_else(|| "Windows x64".to_string());

        let cpu_name = hklm
            .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
            .ok()
            .and_then(|k| k.get_value::<String, _>("ProcessorNameString").ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let gpu_key = hklm
            .open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000")
            .ok();
        let gpu_name = gpu_key
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("DriverDesc").ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown GPU".to_string());
        let gpu_driver = gpu_key
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("DriverVersion").ok())
            .map(|s| format!("v{}", s.trim()))
            .unwrap_or_else(|| "Unknown Driver".to_string());

        return (os_name, cpu_name, gpu_name, gpu_driver);
    }
    #[cfg(not(windows))]
    {
        (
            "Unknown OS".into(),
            "Unknown CPU".into(),
            "Unknown GPU".into(),
            "Unknown Driver".into(),
        )
    }
}

fn read_windows_memory_gb() -> (f64, f64) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{
            GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };
        let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
            let gb = 1024.0 * 1024.0 * 1024.0;
            return (
                status.ullTotalPhys as f64 / gb,
                status.ullAvailPhys as f64 / gb,
            );
        }
    }
    (0.0, 0.0)
}
