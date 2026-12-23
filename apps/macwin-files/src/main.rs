//! MACWIN Files — lightweight file manager MVP (Phase 3).
//! Read-only navigation: list, open folders, open files via Windows
//! associations. No delete/move/rename, no shell registration, no
//! indexing, no background activity. Explorer remains default.

#[cfg(not(windows))]
fn main() {
    // Useful anywhere: list a directory from the CLI.
    let dir = std::env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let (entries, truncated) = macwin_files::list_dir(&dir, 1000);
    for e in &entries {
        println!(
            "{} {:>10}  {}",
            if e.is_dir { "[dir]" } else { "     " },
            macwin_files::format_size(e.size_bytes),
            e.name
        );
    }
    if truncated {
        println!("(truncated at 1000 entries)");
    }
}

#[cfg(windows)]
fn main() {
    if let Err(e) = app::run() {
        eprintln!("macwin-files: {e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod app {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;
    use std::ptr::null_mut;
    use std::sync::Mutex;

    use macwin_files::{format_size, list_dir, parent_of, DirEntry};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetSysColorBrush, InvalidateRect, SetBkMode, SetTextColor, COLOR_WINDOW, DT_LEFT,
        DT_SINGLELINE, DT_VCENTER, PAINTSTRUCT, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetMessageW, LoadCursorW, PostQuitMessage, RegisterClassW, ShowWindow, TranslateMessage,
        CW_USEDEFAULT, IDC_ARROW, MSG, SW_SHOWNORMAL, WM_CLOSE, WM_DESTROY, WM_KEYDOWN,
        WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_PAINT, WNDCLASSW, WS_OVERLAPPEDWINDOW,
    };

    struct State {
        dir: PathBuf,
        entries: Vec<DirEntry>,
        truncated: bool,
        selected: usize,
        scroll: usize,
    }
    static STATE: Mutex<Option<State>> = Mutex::new(None);
    const CAP: usize = 1000;
    const VISIBLE: usize = 24;

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn reload(state: &mut State) {
        let (entries, truncated) = list_dir(&state.dir, CAP);
        state.entries = entries;
        state.truncated = truncated;
        state.selected = 0;
        state.scroll = 0;
    }

    fn open_selected(hwnd: HWND) {
        let target = {
            let mut guard = STATE.lock().unwrap();
            let Some(state) = guard.as_mut() else { return };
            let Some(entry) = state.entries.get(state.selected).cloned() else {
                return;
            };
            if entry.is_dir {
                state.dir = entry.path;
                reload(state);
                None
            } else {
                Some(entry.path)
            }
        };
        if let Some(path) = target {
            let verb = wide("open");
            let file = wide(&path.to_string_lossy());
            let r = unsafe {
                ShellExecuteW(
                    hwnd,
                    verb.as_ptr(),
                    file.as_ptr(),
                    null_mut(),
                    null_mut(),
                    SW_SHOWNORMAL,
                )
            };
            if r as isize <= 32 {
                eprintln!("macwin-files: could not open {}", path.display());
            }
        }
        unsafe { InvalidateRect(hwnd, null_mut(), 1) };
    }

    pub fn run() -> Result<(), String> {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let start = std::env::args()
                .nth(1)
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
                .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from("C:\\"));
            let mut state = State {
                dir: start,
                entries: Vec::new(),
                truncated: false,
                selected: 0,
                scroll: 0,
            };
            reload(&mut state);
            *STATE.lock().unwrap() = Some(state);

            let instance = GetModuleHandleW(null_mut());
            let class = wide("MACWINFiles");
            let wc = WNDCLASSW {
                style: 0x0008, // CS_DBLCLKS
                lpfnWndProc: Some(proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpszMenuName: null_mut(),
                lpszClassName: class.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                return Err("RegisterClassW failed".into());
            }
            let title = wide("MACWIN Files");
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                720,
                560,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW failed".into());
            }
            ShowWindow(hwnd, SW_SHOWNORMAL);
            let mut msg: MSG = std::mem::zeroed();
            loop {
                let r = GetMessageW(&mut msg, null_mut(), 0, 0);
                if r == 0 {
                    break;
                }
                if r == -1 {
                    return Err("GetMessageW failed".into());
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            Ok(())
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.is_null() {
                    let brush = CreateSolidBrush(0x00202020);
                    let mut rect: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rect);
                    FillRect(hdc, &rect, brush);
                    DeleteObject(brush as _);
                    SetBkMode(hdc, TRANSPARENT as i32);
                    SetTextColor(hdc, 0x00F0F0F0);
                    let dpi = GetDpiForWindow(hwnd);
                    let line = macwin_core::scale_for_dpi(24, dpi);
                    let guard = STATE.lock().unwrap();
                    if let Some(state) = guard.as_ref() {
                        let header = format!(
                            "{}{}   (Enter open, Backspace up)",
                            state.dir.display(),
                            if state.truncated { "  [truncated]" } else { "" }
                        );
                        draw(hdc, rect, 0, line, &header);
                        for (i, e) in state
                            .entries
                            .iter()
                            .skip(state.scroll)
                            .take(VISIBLE)
                            .enumerate()
                        {
                            let idx = state.scroll + i;
                            let marker = if idx == state.selected { "› " } else { "  " };
                            let text = if e.is_dir {
                                format!("{marker}[{}]", e.name)
                            } else {
                                format!("{marker}{}  ({})", e.name, format_size(e.size_bytes))
                            };
                            draw(hdc, rect, (i as i32 + 1) * line, line, &text);
                        }
                    }
                    EndPaint(hwnd, &ps);
                }
                0
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                let line = macwin_core::scale_for_dpi(24, GetDpiForWindow(hwnd));
                let row = y / line - 1;
                if row >= 0 {
                    let mut guard = STATE.lock().unwrap();
                    if let Some(state) = guard.as_mut() {
                        let idx = state.scroll + row as usize;
                        if idx < state.entries.len() {
                            state.selected = idx;
                        }
                    }
                    drop(guard);
                    InvalidateRect(hwnd, null_mut(), 1);
                    if msg == WM_LBUTTONDBLCLK {
                        open_selected(hwnd);
                    }
                }
                0
            }
            WM_KEYDOWN => {
                match wp as u16 {
                    0x28 => move_sel(1),  // Down
                    0x26 => move_sel(-1), // Up
                    0x0D => open_selected(hwnd),
                    0x08 => {
                        // Backspace: parent folder
                        let mut guard = STATE.lock().unwrap();
                        if let Some(state) = guard.as_mut() {
                            if let Some(parent) = parent_of(&state.dir) {
                                state.dir = parent;
                                reload(state);
                            }
                        }
                        drop(guard);
                        InvalidateRect(hwnd, null_mut(), 1);
                    }
                    _ => {}
                }
                if wp as u16 == 0x28 || wp as u16 == 0x26 {
                    InvalidateRect(hwnd, null_mut(), 1);
                }
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    fn move_sel(delta: i32) {
        let mut guard = STATE.lock().unwrap();
        if let Some(state) = guard.as_mut() {
            if state.entries.is_empty() {
                return;
            }
            let next =
                (state.selected as i32 + delta).clamp(0, state.entries.len() as i32 - 1) as usize;
            state.selected = next;
            if next < state.scroll {
                state.scroll = next;
            } else if next >= state.scroll + VISIBLE {
                state.scroll = next - VISIBLE + 1;
            }
        }
    }

    unsafe fn draw(
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        rect: RECT,
        top: i32,
        height: i32,
        text: &str,
    ) {
        let mut r = RECT {
            left: rect.left + 12,
            top: rect.top + top,
            right: rect.right - 12,
            bottom: rect.top + top + height,
        };
        let w = wide(text);
        DrawTextW(
            hdc,
            w.as_ptr(),
            -1,
            &mut r,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    }
}
