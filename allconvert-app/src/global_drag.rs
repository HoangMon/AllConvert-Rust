use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum GlobalDragEvent {
    CtrlDragStarted { screen_x: i32, screen_y: i32 },
    TabFlip,
    EscapeCancel,
    MouseReleased,
}

/// Zero-lag Win32 global cursor & modifier watcher.
/// Opens the floating Radial Donut Wheel right under the cursor when the user
/// holds Ctrl and drags a file anywhere in Windows Explorer / Desktop.
pub struct GlobalDragWatcher {
    enabled: Arc<AtomicBool>,
    overlay_open: Arc<AtomicBool>,
    events: Arc<Mutex<Vec<GlobalDragEvent>>>,
}

impl GlobalDragWatcher {
    pub fn start(initial_enabled: bool, repaint_ctx: egui::Context) -> Self {
        let enabled = Arc::new(AtomicBool::new(initial_enabled));
        let overlay_open = Arc::new(AtomicBool::new(false));
        let events = Arc::new(Mutex::new(Vec::new()));

        let w_enabled = enabled.clone();
        let w_overlay = overlay_open.clone();
        let w_events = events.clone();

        std::thread::spawn(move || {
            Self::poll_loop(w_enabled, w_overlay, w_events, repaint_ctx);
        });

        Self {
            enabled,
            overlay_open,
            events,
        }
    }

    pub fn set_enabled(&self, val: bool) {
        self.enabled.store(val, Ordering::Relaxed);
    }

    pub fn set_overlay_open(&self, open: bool) {
        self.overlay_open.store(open, Ordering::Relaxed);
    }

    pub fn drain_events(&self) -> Vec<GlobalDragEvent> {
        if let Ok(mut q) = self.events.lock() {
            std::mem::take(&mut *q)
        } else {
            Vec::new()
        }
    }

    /// Returns current global physical cursor position `(x, y)` on Windows.
    pub fn cursor_screen_pos() -> Option<(i32, i32)> {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
            let mut pt = POINT { x: 0, y: 0 };
            if unsafe { GetCursorPos(&mut pt) } != 0 {
                return Some((pt.x, pt.y));
            }
        }
        None
    }

    /// Applies Win32 `WS_EX_LAYERED` + `LWA_COLORKEY` + `WS_EX_NOACTIVATE` + DWM borderless
    /// to the floating Radial Wheel window so its background is 100% transparent with zero black border.
    pub fn apply_layered_colorkey(window_title: &str, r: u8, g: u8, b: u8) {
        #[cfg(windows)]
        {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::Graphics::Dwm::{
                DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE,
                DWMWCP_DONOTROUND,
            };
            use windows_sys::Win32::Graphics::Gdi::{CreateEllipticRgn, SetWindowRgn};
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                FindWindowW, GetClientRect, GetWindowLongW, SetLayeredWindowAttributes,
                SetWindowLongW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE, LWA_COLORKEY,
                SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
                WS_BORDER, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_THICKFRAME,
            };

            let mut wide: Vec<u16> = OsStr::new(window_title).encode_wide().collect();
            wide.push(0);

            unsafe {
                let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
                if hwnd.is_null() {
                    return;
                }

                // Strip any residual border styles
                let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
                let clean_style = style & !(WS_BORDER | WS_THICKFRAME);
                if clean_style != style {
                    SetWindowLongW(hwnd, GWL_STYLE, clean_style as i32);
                }

                // Add WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
                let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                let target_ex = ex_style | WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
                if target_ex != ex_style {
                    SetWindowLongW(hwnd, GWL_EXSTYLE, target_ex as i32);
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
                    );

                    // Clip the overlay HWND to a circle so outer square corners can never show
                    let mut rc: RECT = std::mem::zeroed();
                    if GetClientRect(hwnd, &mut rc) != 0 && rc.right > 0 && rc.bottom > 0 {
                        let rgn = CreateEllipticRgn(0, 0, rc.right + 1, rc.bottom + 1);
                        if !rgn.is_null() {
                            // Ownership of `rgn` transfers to Windows upon success
                            SetWindowRgn(hwnd, rgn, 1);
                        }
                    }
                }

                // Windows COLORREF is 0x00BBGGRR
                let colorref: u32 = (r as u32) | ((g as u32) << 8) | ((b as u32) << 16);
                SetLayeredWindowAttributes(hwnd, colorref, 255, LWA_COLORKEY);

                // Remove Windows 11 DWM rounded corner & rectangular border outline
                let no_round: u32 = DWMWCP_DONOTROUND as u32;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                    &no_round as *const u32 as *const _,
                    std::mem::size_of::<u32>() as u32,
                );
                let no_border: u32 = 0xFFFF_FFFE; // DWMWA_COLOR_NONE
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_BORDER_COLOR as u32,
                    &no_border as *const u32 as *const _,
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (window_title, r, g, b);
        }
    }

    /// Trims unused startup, shader-compiler, and idle heap pages while keeping the
    /// OpenGL (`egui`/`glow`) context 100% alive and warm for instant wakeup.
    pub fn trim_working_set() {
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapCompact};
            use windows_sys::Win32::System::Threading::{
                GetCurrentProcess, SetProcessWorkingSetSize,
            };
            unsafe {
                let heap = GetProcessHeap();
                if !heap.is_null() {
                    let _ = HeapCompact(heap, 0);
                }
                let _ = SetProcessWorkingSetSize(
                    GetCurrentProcess(),
                    usize::MAX,
                    usize::MAX,
                );
            }
        }
    }

    #[cfg(windows)]
    fn is_key_down(vk: i32) -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
    }

    /// Returns `true` ONLY when the mouse press originated inside a Windows Explorer
    /// file pane or the Windows Desktop (never in browsers, editors, or text boxes).
    #[cfg(windows)]
    fn is_file_shell_origin(x: i32, y: i32) -> bool {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetAncestor, GetClassNameW, WindowFromPoint, GA_ROOT,
        };

        unsafe {
            let child = WindowFromPoint(POINT { x, y });
            if child.is_null() {
                return false;
            }

            let mut buf = [0u16; 128];
            let child_len = GetClassNameW(child, buf.as_mut_ptr(), buf.len() as i32) as usize;
            let child_class = String::from_utf16_lossy(&buf[..child_len]);

            // Never trigger when dragging/selecting text inside edit boxes (e.g. Explorer search/address bar)
            if child_class.eq_ignore_ascii_case("Edit")
                || child_class.contains("RichEdit")
                || child_class.contains("TextBox")
            {
                return false;
            }

            let root = GetAncestor(child, GA_ROOT);
            if root.is_null() {
                return false;
            }
            let root_len = GetClassNameW(root, buf.as_mut_ptr(), buf.len() as i32) as usize;
            let root_class = String::from_utf16_lossy(&buf[..root_len]);

            // Only allow actual Windows Explorer windows or the Desktop — never Open/Save
            // File Dialogs (`#32770`), browsers, editors, or other apps.
            matches!(
                root_class.as_str(),
                "CabinetWClass" | "ExploreWClass" | "Progman" | "WorkerW"
            )
        }
    }

    fn poll_loop(
        enabled: Arc<AtomicBool>,
        overlay_open: Arc<AtomicBool>,
        events: Arc<Mutex<Vec<GlobalDragEvent>>>,
        ctx: egui::Context,
    ) {
        #[cfg(windows)]
        {
            const VK_LBUTTON: i32 = 0x01;
            const VK_TAB: i32 = 0x09;
            const VK_CONTROL: i32 = 0x11;
            const VK_ESCAPE: i32 = 0x1B;
            const DRAG_THRESHOLD_PX: f64 = 18.0;

            let mut was_left_down = false;
            let mut origin = (0i32, 0i32);
            let mut started_in_shell = false;
            let mut triggered_this_drag = false;
            let mut was_tab_down = false;

            loop {
                std::thread::sleep(Duration::from_millis(25));

                if !enabled.load(Ordering::Relaxed) {
                    was_left_down = false;
                    started_in_shell = false;
                    triggered_this_drag = false;
                    continue;
                }

                let left_down = Self::is_key_down(VK_LBUTTON);
                let Some(cur) = Self::cursor_screen_pos() else {
                    continue;
                };
                let is_open = overlay_open.load(Ordering::Relaxed);

                if left_down && !was_left_down {
                    origin = cur;
                    started_in_shell = Self::is_file_shell_origin(cur.0, cur.1);
                    triggered_this_drag = false;
                } else if left_down && was_left_down {
                    if started_in_shell
                        && !triggered_this_drag
                        && !is_open
                        && Self::is_key_down(VK_CONTROL)
                    {
                        let dx = (cur.0 - origin.0) as f64;
                        let dy = (cur.1 - origin.1) as f64;
                        if (dx * dx + dy * dy).sqrt() >= DRAG_THRESHOLD_PX {
                            triggered_this_drag = true;
                            if let Ok(mut q) = events.lock() {
                                q.push(GlobalDragEvent::CtrlDragStarted {
                                    screen_x: cur.0,
                                    screen_y: cur.1,
                                });
                            }
                            ctx.request_repaint();
                        }
                    }

                    if is_open {
                        if Self::is_key_down(VK_ESCAPE) {
                            if let Ok(mut q) = events.lock() {
                                q.push(GlobalDragEvent::EscapeCancel);
                            }
                            ctx.request_repaint();
                        }
                        let tab_down = Self::is_key_down(VK_TAB);
                        if tab_down && !was_tab_down {
                            if let Ok(mut q) = events.lock() {
                                q.push(GlobalDragEvent::TabFlip);
                            }
                            ctx.request_repaint();
                        }
                        was_tab_down = tab_down;
                        // Keep overlay repainting smoothly while dragging so hover pop-out tracks cursor
                        ctx.request_repaint();
                    }
                } else if !left_down && was_left_down {
                    triggered_this_drag = false;
                    if is_open {
                        if let Ok(mut q) = events.lock() {
                            q.push(GlobalDragEvent::MouseReleased);
                        }
                        ctx.request_repaint();
                    }
                }

                was_left_down = left_down;
            }
        }
        #[cfg(not(windows))]
        {
            let _ = (enabled, overlay_open, events, ctx);
        }
    }
}
