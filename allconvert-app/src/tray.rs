use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum TrayEvent {
    OpenMain,
    OpenWheel,
    OpenSettings,
}

#[cfg(windows)]
static SAVED_WINDOW_POS: std::sync::Mutex<Option<(i32, i32)>> = std::sync::Mutex::new(None);

/// Parks the main window off-screen with `WS_EX_TOOLWINDOW` (invisible on screen, Taskbar, and Alt+Tab)
/// while keeping `WS_VISIBLE` intact so `winit`/`eframe` continues pumping `Ctrl+Drag` Radial Wheel events.
pub fn hide_main_window_to_tray_win32() {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, GetWindowLongW, GetWindowRect, SetWindowLongW, SetWindowPos, GWL_EXSTYLE,
            SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_APPWINDOW,
            WS_EX_TOOLWINDOW,
        };
        let mut title: Vec<u16> = OsStr::new("AllConvert Rust").encode_wide().collect();
        title.push(0);
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if hwnd.is_null() {
                return;
            }
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rc) != 0 && rc.left > -10_000 && rc.top > -10_000 {
                if let Ok(mut saved) = SAVED_WINDOW_POS.lock() {
                    *saved = Some((rc.left, rc.top));
                }
            }
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let hidden_ex = (ex | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW;
            SetWindowLongW(hwnd, GWL_EXSTYLE, hidden_ex as i32);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                -32_000,
                -32_000,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

/// Directly restores and focuses the main `AllConvert Rust` window from System Tray at the Win32 level.
pub fn restore_main_window_win32() {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, GetWindowLongW, SetForegroundWindow, SetWindowLongW, SetWindowPos,
            ShowWindow, GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW,
            SW_RESTORE, SW_SHOW, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
        };
        let mut title: Vec<u16> = OsStr::new("AllConvert Rust").encode_wide().collect();
        title.push(0);
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                let visible_ex = (ex & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW;
                SetWindowLongW(hwnd, GWL_EXSTYLE, visible_ex as i32);

                let (rx, ry) = SAVED_WINDOW_POS
                    .lock()
                    .ok()
                    .and_then(|g| *g)
                    .unwrap_or((180, 100));

                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    rx,
                    ry,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
                ShowWindow(hwnd, SW_SHOW);
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
        }
    }
}

/// Native Windows System Tray (`Shell_NotifyIconW`) with a fixed `NIF_GUID` and
/// synchronous `NIM_DELETE` on shutdown so there is strictly at most ONE tray icon.
pub struct SystemTray {
    events: Arc<Mutex<Vec<TrayEvent>>>,
    #[cfg(windows)]
    hwnd_raw: Arc<std::sync::atomic::AtomicIsize>,
}

impl SystemTray {
    pub fn start(repaint_ctx: egui::Context) -> Self {
        let events = Arc::new(Mutex::new(Vec::new()));
        #[cfg(windows)]
        let hwnd_raw = Arc::new(std::sync::atomic::AtomicIsize::new(0));

        #[cfg(windows)]
        {
            let ev_clone = events.clone();
            let hwnd_clone = hwnd_raw.clone();
            std::thread::spawn(move || {
                win32_tray::run_tray_loop(ev_clone, hwnd_clone, repaint_ctx);
            });
        }
        #[cfg(not(windows))]
        {
            let _ = repaint_ctx;
        }

        Self {
            events,
            #[cfg(windows)]
            hwnd_raw,
        }
    }

    pub fn drain_events(&self) -> Vec<TrayEvent> {
        if let Ok(mut q) = self.events.lock() {
            std::mem::take(&mut *q)
        } else {
            Vec::new()
        }
    }

    /// Synchronously deletes the tray icon (prevents ghost icons when exiting quickly).
    pub fn shutdown(&self) {
        #[cfg(windows)]
        {
            use std::sync::atomic::Ordering;
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
            let raw = self.hwnd_raw.swap(0, Ordering::SeqCst);
            if raw != 0 {
                let hwnd = raw as *mut _;
                unsafe {
                    win32_tray::remove_tray_icon(hwnd);
                    PostMessageW(hwnd, WM_CLOSE, 0, 0);
                }
            }
        }
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(windows)]
mod win32_tray {
    use super::TrayEvent;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};
    use windows_sys::core::GUID;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_GUID, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
        NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostQuitMessage, RegisterClassW,
        SetForegroundWindow, TrackPopupMenu, TranslateMessage, IDI_APPLICATION, MF_SEPARATOR,
        MF_STRING, MSG, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_CLOSE,
        WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW,
    };

    const WM_TRAYICON: u32 = WM_APP + 42;
    const TRAY_UID: u32 = 1001;
    const CMD_OPEN: usize = 1;
    const CMD_WHEEL: usize = 2;
    const CMD_SETTINGS: usize = 3;
    const CMD_EXIT: usize = 4;

    /// Permanent GUID uniquely identifying AllConvert Rust's single System Tray icon.
    const TRAY_GUID: GUID = GUID {
        data1: 0xA11C_0A7E,
        data2: 0x5255,
        data3: 0x5354,
        data4: [0x8B, 0x41, 0x41, 0x4C, 0x4C, 0x43, 0x4F, 0x4E],
    };

    struct TrayShared {
        events: Arc<Mutex<Vec<TrayEvent>>>,
        ctx: egui::Context,
    }

    static TRAY_SHARED: OnceLock<TrayShared> = OnceLock::new();

    fn to_wide(s: &str) -> Vec<u16> {
        let mut w: Vec<u16> = OsStr::new(s).encode_wide().collect();
        w.push(0);
        w
    }

    fn push_event(ev: TrayEvent) {
        if let Some(shared) = TRAY_SHARED.get() {
            if let Ok(mut q) = shared.events.lock() {
                q.push(ev);
            }
            if matches!(
                ev,
                TrayEvent::OpenMain | TrayEvent::OpenWheel | TrayEvent::OpenSettings
            ) {
                super::restore_main_window_win32();
            }
            shared.ctx.request_repaint();
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TRAYICON => {
                let mouse_msg = (lparam & 0xFFFF) as u32;
                match mouse_msg {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        push_event(TrayEvent::OpenMain);
                    }
                    WM_RBUTTONUP => {
                        show_context_menu(hwnd);
                    }
                    _ => {}
                }
                0
            }
            WM_CLOSE => {
                remove_tray_icon(hwnd);
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                remove_tray_icon(hwnd);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe fn show_context_menu(hwnd: HWND) {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let open_lbl = to_wide("Open AllConvert Rust");
        let wheel_lbl = to_wide("Quick Radial Wheel");
        let set_lbl = to_wide("Settings");
        let exit_lbl = to_wide("Exit");

        AppendMenuW(menu, MF_STRING, CMD_OPEN, open_lbl.as_ptr());
        AppendMenuW(menu, MF_STRING, CMD_WHEEL, wheel_lbl.as_ptr());
        AppendMenuW(menu, MF_STRING, CMD_SETTINGS, set_lbl.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, CMD_EXIT, exit_lbl.as_ptr());

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        ) as usize;
        DestroyMenu(menu);

        match cmd {
            CMD_OPEN => push_event(TrayEvent::OpenMain),
            CMD_WHEEL => push_event(TrayEvent::OpenWheel),
            CMD_SETTINGS => push_event(TrayEvent::OpenSettings),
            CMD_EXIT => {
                remove_tray_icon(hwnd);
                std::process::exit(0);
            }
            _ => {}
        }
    }

    pub unsafe fn remove_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_GUID;
        nid.guidItem = TRAY_GUID;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    pub fn run_tray_loop(
        events: Arc<Mutex<Vec<TrayEvent>>>,
        hwnd_out: Arc<AtomicIsize>,
        ctx: egui::Context,
    ) {
        let _ = TRAY_SHARED.set(TrayShared { events, ctx });

        unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("AllConvertRustTrayWnd");
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }
            hwnd_out.store(hwnd as isize, Ordering::SeqCst);

            // Purge any stale/ghost icon from a previous run with the same GUID
            remove_tray_icon(hwnd);

            #[allow(clippy::manual_dangling_ptr)]
            let mut hicon = LoadIconW(hinstance, 1usize as *const u16);
            if hicon.is_null() {
                hicon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
            }

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_UID;
            nid.uFlags = NIF_GUID | NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.guidItem = TRAY_GUID;
            nid.uCallbackMessage = WM_TRAYICON;
            nid.hIcon = hicon;

            let tip = to_wide("AllConvert Rust (Ctrl+Drag Radial Wheel)");
            let copy_len = tip.len().min(nid.szTip.len() - 1);
            nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

            // If NIM_ADD fails because an orphaned GUID entry existed, delete and re-add once
            if Shell_NotifyIconW(NIM_ADD, &nid) == 0 {
                remove_tray_icon(hwnd);
                Shell_NotifyIconW(NIM_ADD, &nid);
            }

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}
