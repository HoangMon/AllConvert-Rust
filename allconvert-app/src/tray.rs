use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    OpenMain,
    OpenWheel,
    OpenSettings,
    Exit,
}

/// Native Windows System Tray (`Shell_NotifyIconW`) running on a lightweight dedicated Win32 message thread.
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

    pub fn shutdown(&self) {
        #[cfg(windows)]
        {
            use std::sync::atomic::Ordering;
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
            let raw = self.hwnd_raw.load(Ordering::Relaxed);
            if raw != 0 {
                unsafe {
                    PostMessageW(raw as *mut _, WM_CLOSE, 0, 0);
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
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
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
            CMD_EXIT => push_event(TrayEvent::Exit),
            _ => {}
        }
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_UID;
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
            hwnd_out.store(hwnd as isize, Ordering::Relaxed);

            // Load embedded AppIcon.ico (resource ID 1 from winresource) with system fallback
            let mut hicon = LoadIconW(hinstance, 1usize as *const u16);
            if hicon.is_null() {
                hicon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
            }

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_UID;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAYICON;
            nid.hIcon = hicon;

            let tip = to_wide("AllConvert Rust (Ctrl+Drag Radial Wheel)");
            let copy_len = tip.len().min(nid.szTip.len() - 1);
            nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

            Shell_NotifyIconW(NIM_ADD, &nid);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}
