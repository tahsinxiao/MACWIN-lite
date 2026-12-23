//! MACWIN Lite desktop prototype (Phase 1).
//!
//! This is an **ordinary Windows application**. It does not replace Explorer,
//! does not write shell registry values, does not hide the taskbar, and can
//! be closed at any time with no system state to restore. See
//! `docs/rust-windows-approach.md` and ADR-0002/0003.
//!
//! Phase 1 scope: one top-bar-style window showing a live clock, proving
//! native Win32 window creation, message handling, per-monitor DPI
//! awareness, GDI text rendering, a 1-second timer, and safe shutdown.

#[cfg(not(windows))]
fn main() {
    eprintln!(
        "macwin-desktop is a Windows application. \
         Build for x86_64-pc-windows-msvc and run on Windows 11. \
         Core logic tests run on any platform: cargo test -p macwin-core"
    );
}

#[cfg(windows)]
fn main() {
    if let Err(err) = windows_app::run() {
        eprintln!("macwin-desktop: fatal error: {err}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod windows_app {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;

    use macwin_core::{format_log_line, scale_for_dpi, DesktopConfig, LogLevel, TimeOfDay};
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, DrawTextW, EndPaint, GetSysColorBrush, InvalidateRect, SetBkMode, COLOR_WINDOW,
        DT_CENTER, DT_SINGLELINE, DT_VCENTER, PAINTSTRUCT, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    use windows_sys::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetMessageW, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassW, SetTimer,
        SetWindowPos, ShowWindow, TranslateMessage, CW_USEDEFAULT, IDC_ARROW, MINMAXINFO, MSG,
        SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOW, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE,
        WM_DPICHANGED, WM_GETMINMAXINFO, WM_PAINT, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW,
    };

    const TIMER_ID_CLOCK: usize = 1;
    const CLASS_NAME: &str = "MACWINDesktopPrototype";

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn last_error(context: &str) -> String {
        format!("{context}: {}", std::io::Error::last_os_error())
    }

    pub fn run() -> Result<(), String> {
        unsafe {
            // Per-monitor DPI awareness v2: correct scaling when the window
            // moves between monitors with different DPI. Failure is non-fatal
            // (e.g. awareness already set by manifest); we continue and the
            // window is simply scaled by Windows.
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

            let instance = GetModuleHandleW(null_mut());
            if instance.is_null() {
                return Err(last_error("GetModuleHandleW failed"));
            }

            let class_name = wide(CLASS_NAME);
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpszMenuName: null_mut(),
                lpszClassName: class_name.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                return Err(last_error("RegisterClassW failed"));
            }

            let title = wide("MACWIN Lite — Desktop Prototype (Phase 1)");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                720,
                scale_for_dpi(DesktopConfig::default().top_bar_height_design_px * 4, 96),
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err(last_error("CreateWindowExW failed"));
            }

            // 1-second clock tick. Timer failure is reported, not hidden:
            // the window still works, but the clock will not refresh.
            if SetTimer(hwnd, TIMER_ID_CLOCK, 1000, None) == 0 {
                log(LogLevel::Warn, "SetTimer failed; clock will not refresh");
            }

            ShowWindow(hwnd, SW_SHOW);

            // Standard message loop. GetMessageW returns 0 on WM_QUIT and
            // -1 on error; both end the loop, error is reported.
            let mut msg: MSG = std::mem::zeroed();
            loop {
                let result = GetMessageW(&mut msg, null_mut(), 0, 0);
                if result == 0 {
                    break;
                }
                if result == -1 {
                    return Err(last_error("GetMessageW failed"));
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            Ok(())
        }
    }

    fn log(level: LogLevel, message: &str) {
        let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut st) };
        let time = TimeOfDay::new(st.wHour as u8, st.wMinute as u8, st.wSecond as u8).unwrap_or(
            TimeOfDay {
                hour: 0,
                minute: 0,
                second: 0,
            },
        );
        eprintln!(
            "{}",
            format_log_line(time, level, "macwin-desktop", message)
        );
    }

    fn current_clock_text() -> String {
        let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut st) };
        match TimeOfDay::new(st.wHour as u8, st.wMinute as u8, st.wSecond as u8) {
            Some(t) => format!("MACWIN Lite prototype   {}", t.format_hh_mm_ss()),
            None => "MACWIN Lite prototype".to_string(),
        }
    }

    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_TIMER => {
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.is_null() {
                    let mut rect: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rect);
                    // Reserve a top-bar-height band at the top; the clock is
                    // centered in it. DPI-scaled so it tracks monitor DPI.
                    let dpi = GetDpiForWindow(hwnd);
                    rect.bottom =
                        scale_for_dpi(DesktopConfig::default().top_bar_height_design_px, dpi);
                    SetBkMode(hdc, TRANSPARENT as i32);
                    let text = wide(&current_clock_text());
                    DrawTextW(
                        hdc,
                        text.as_ptr(),
                        -1,
                        &mut rect,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    EndPaint(hwnd, &ps);
                }
                0
            }
            WM_DPICHANGED => {
                // lparam points to the suggested new window rectangle for the
                // new DPI. Apply it verbatim; repaint happens via WM_PAINT.
                let suggested = lparam as *const RECT;
                if !suggested.is_null() {
                    let r = &*suggested;
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_DISPLAYCHANGE => {
                // Monitor added/removed or resolution changed: repaint with
                // current DPI. No state is cached across displays.
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_GETMINMAXINFO => {
                let info = lparam as *mut MINMAXINFO;
                if !info.is_null() {
                    let dpi = GetDpiForWindow(hwnd);
                    (*info).ptMinTrackSize.x = scale_for_dpi(320, dpi);
                    (*info).ptMinTrackSize.y = scale_for_dpi(96, dpi);
                }
                0
            }
            WM_CLOSE => {
                // Safe shutdown: no state to persist, no shell to restore.
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                // Resource cleanup: stop the clock timer before quitting.
                KillTimer(hwnd, TIMER_ID_CLOCK);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}
