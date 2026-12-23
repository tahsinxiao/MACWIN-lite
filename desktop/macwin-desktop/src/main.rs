//! MACWIN Lite desktop experience (Phase 2).
//!
//! Top bar + dock + launcher + control-center shortcuts in ONE ordinary
//! Windows process. Explorer remains the shell: no Winlogon/registry
//! takeover, no taskbar hiding, no services. Closing the top bar (or killing
//! the process) leaves Windows exactly as it was. See ADR-0002/0003/0006 and
//! docs/windows-api-research.md.
//!
//! Rendering is GDI (opaque, driver-independent) for the 4 GB/HDD tier;
//! Direct2D is a later, measured step. Updates are message/timer driven:
//! one 1-second clock timer, no polling loops, no background indexing. The
//! launcher scans Start Menu shortcuts once, on first open, then caches.

#[cfg(not(windows))]
fn main() {
    eprintln!(
        "macwin-desktop is a Windows application. Build for \
         x86_64-pc-windows-msvc and run on Windows 11. Core tests: \
         cargo test -p macwin-core"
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
    use std::path::PathBuf;
    use std::ptr::null_mut;
    use std::sync::Mutex;

    use macwin_core::{
        dedup_apps, dock_hit_test, dock_width, format_battery, format_log_line, parse_settings,
        resolve_app, scale_for_dpi, search_apps, AppEntry, DesktopConfig, LaunchRequest, LogLevel,
        Settings, TimeOfDay, REGISTERED_APPS,
    };
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, SYSTEMTIME, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetSysColorBrush, InvalidateRect, SetBkMode, SetTextColor, COLOR_WINDOW, DT_CENTER,
        DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, PAINTSTRUCT, TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    use windows_sys::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
        GetForegroundWindow, GetMessageW, GetWindowTextW, KillTimer, LoadCursorW, PostQuitMessage,
        RegisterClassW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow,
        SystemParametersInfoW, TranslateMessage, HWND_TOPMOST, IDC_ARROW, MINMAXINFO, MSG,
        SPI_GETWORKAREA, SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WM_CHAR,
        WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_GETMINMAXINFO, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };

    const TIMER_CLOCK: usize = 1;
    const BAR_CLASS: &str = "MACWINTopBar";
    const DOCK_CLASS: &str = "MACWINDock";
    const PANEL_CLASS: &str = "MACWINPanel"; // launcher + control center share a class

    #[derive(Default)]
    struct State {
        bar: HWND,
        dock: HWND,
        launcher: HWND,
        control: HWND,
        apps: Vec<AppEntry>,
        apps_scanned: bool,
        query: String,
        selected: usize,
        prev_foreground: HWND,
    }
    // HWND is a raw pointer; State is only touched on the UI thread.
    unsafe impl Send for State {}
    static STATE: Mutex<State> = Mutex::new(State {
        bar: null_mut(),
        dock: null_mut(),
        launcher: null_mut(),
        control: null_mut(),
        apps: Vec::new(),
        apps_scanned: false,
        query: String::new(),
        selected: 0,
        prev_foreground: null_mut(),
    });

    const PINNED: [(&str, &str); 6] = [
        ("Apps", ""), // opens launcher
        ("Files", "explorer.exe"),
        ("MACWIN Files", "@macwin-files"), // registered app, discovered at runtime
        ("Notepad", "notepad.exe"),
        ("Calc", "calc.exe"),
        ("Settings", "ms-settings:"),
    ];
    const CONTROL_SHORTCUTS: [(&str, &str); 4] = [
        ("Sound settings", "ms-settings:sound"),
        ("Network settings", "ms-settings:network"),
        ("Power & battery", "ms-settings:powersleep"),
        ("Display settings", "ms-settings:display"),
    ];

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
    fn last_error(ctx: &str) -> String {
        format!("{ctx}: {}", std::io::Error::last_os_error())
    }
    fn now() -> (SYSTEMTIME, TimeOfDay) {
        let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut st) };
        let t = TimeOfDay::new(st.wHour as u8, st.wMinute as u8, st.wSecond as u8).unwrap_or(
            TimeOfDay {
                hour: 0,
                minute: 0,
                second: 0,
            },
        );
        (st, t)
    }
    fn log(level: LogLevel, msg: &str) {
        let (_, t) = now();
        eprintln!("{}", format_log_line(t, level, "macwin-desktop", msg));
    }

    fn launch(target: &str) {
        let req = match LaunchRequest::new(target) {
            Ok(r) => r,
            Err(e) => {
                log(LogLevel::Warn, e);
                return;
            }
        };
        let verb = wide("open");
        let file = wide(&req.target);
        let result = unsafe {
            ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                null_mut(),
                null_mut(),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW returns >32 on success (documented legacy contract).
        if result as isize <= 32 {
            log(LogLevel::Warn, &format!("launch failed: {}", req.target));
        }
    }

    fn work_area() -> RECT {
        let mut rect: RECT = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut rect as *mut RECT as *mut core::ffi::c_void,
                0,
            )
        };
        if ok == 0 {
            log(
                LogLevel::Warn,
                "SPI_GETWORKAREA failed; using fallback area",
            );
            RECT {
                left: 0,
                top: 0,
                right: 1280,
                bottom: 720,
            }
        } else {
            rect
        }
    }

    fn battery_text() -> String {
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
            return format_battery(None, false);
        }
        // BatteryLifePercent 255 = unknown; BatteryFlag 128 = no battery.
        let percent = if status.BatteryLifePercent > 100 || status.BatteryFlag == 128 {
            None
        } else {
            Some(status.BatteryLifePercent)
        };
        format_battery(percent, status.ACLineStatus == 1 && percent.is_some())
    }

    fn active_window_title() -> String {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return String::new();
            }
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len <= 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..len as usize])
        }
    }

    fn scan_start_menu() -> Vec<AppEntry> {
        let mut roots: Vec<PathBuf> = Vec::new();
        for var in ["ProgramData", "APPDATA"] {
            if let Ok(base) = std::env::var(var) {
                roots.push(
                    PathBuf::from(base)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Start Menu")
                        .join("Programs"),
                );
            }
        }
        let mut apps = Vec::new();
        for root in roots {
            collect_shortcuts(&root, 0, &mut apps);
        }
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        dedup_apps(&mut apps);
        apps
    }

    fn collect_shortcuts(dir: &std::path::Path, depth: u32, out: &mut Vec<AppEntry>) {
        if depth > 4 || out.len() > 2000 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_shortcuts(&path, depth + 1, out);
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
            {
                if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                    out.push(AppEntry {
                        name: name.to_string(),
                        target: path.to_string_lossy().into_owned(),
                    });
                }
            }
        }
    }

    fn register_class(
        instance: windows_sys::Win32::Foundation::HINSTANCE,
        name: &str,
        proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
    ) -> Result<Vec<u16>, String> {
        let class_name = wide(name);
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
            hbrBackground: unsafe { GetSysColorBrush(COLOR_WINDOW) },
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };
        if unsafe { RegisterClassW(&wc) } == 0 {
            return Err(last_error("RegisterClassW failed"));
        }
        Ok(class_name)
    }

    #[allow(clippy::too_many_arguments)]
    fn create_window(
        instance: windows_sys::Win32::Foundation::HINSTANCE,
        class: &[u16],
        title: &str,
        ex_style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<HWND, String> {
        let title_w = wide(title);
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                class.as_ptr(),
                title_w.as_ptr(),
                WS_POPUP,
                x,
                y,
                w,
                h,
                null_mut(),
                null_mut(),
                instance,
                null_mut(),
            )
        };
        if hwnd.is_null() {
            Err(last_error("CreateWindowExW failed"))
        } else {
            Ok(hwnd)
        }
    }

    pub fn run() -> Result<(), String> {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(null_mut());
            if instance.is_null() {
                return Err(last_error("GetModuleHandleW failed"));
            }
            let bar_class = register_class(instance, BAR_CLASS, bar_proc)?;
            let dock_class = register_class(instance, DOCK_CLASS, dock_proc)?;
            let panel_class = register_class(instance, PANEL_CLASS, panel_proc)?;

            let area = work_area();
            let _cfg = DesktopConfig::default();
            let bar_h = scale_for_dpi(settings().top_bar_height_design_px, 96);
            let bar = create_window(
                instance,
                &bar_class,
                "MACWIN Lite",
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                area.left,
                area.top,
                area.right - area.left,
                bar_h,
            )?;
            let dock_w = dock_width(PINNED.len(), 56, 8, 96);
            let dock_h = scale_for_dpi(64, 96);
            let dock = create_window(
                instance,
                &dock_class,
                "MACWIN Dock",
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                area.left + (area.right - area.left - dock_w) / 2,
                area.bottom - dock_h - scale_for_dpi(8, 96),
                dock_w,
                dock_h,
            )?;
            let launcher = create_window(
                instance,
                &panel_class,
                "MACWIN Launcher",
                WS_EX_TOOLWINDOW,
                area.left + scale_for_dpi(16, 96),
                area.bottom - scale_for_dpi(416, 96),
                scale_for_dpi(420, 96),
                scale_for_dpi(400, 96),
            )?;
            let control = create_window(
                instance,
                &panel_class,
                "MACWIN Control Center",
                WS_EX_TOOLWINDOW,
                area.right - scale_for_dpi(336, 96),
                area.top + bar_h + scale_for_dpi(8, 96),
                scale_for_dpi(320, 96),
                scale_for_dpi(260, 96),
            )?;

            {
                let mut st = STATE.lock().unwrap();
                st.bar = bar;
                st.dock = dock;
                st.launcher = launcher;
                st.control = control;
            }
            if SetTimer(bar, TIMER_CLOCK, 1000, None) == 0 {
                log(LogLevel::Warn, "SetTimer failed; clock will not refresh");
            }
            // Non-activating: bar/dock must never steal foreground, or
            // GetForegroundWindow would report MACWIN itself as the
            // active application. Panels still activate for keyboard.
            ShowWindow(bar, SW_SHOWNOACTIVATE);
            ShowWindow(dock, SW_SHOWNOACTIVATE);
            // Launcher/control stay hidden until invoked.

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

    /// Recompute bar/dock geometry from the current work area and DPI.
    /// Panels keep their size; multi-monitor bars remain a documented
    /// limitation (primary work area only).
    fn layout_windows() {
        let (bar, dock) = {
            let st = STATE.lock().unwrap();
            (st.bar, st.dock)
        };
        if bar.is_null() || dock.is_null() {
            return;
        }
        let area = work_area();
        unsafe {
            let dpi = GetDpiForWindow(bar);
            let bar_h = scale_for_dpi(settings().top_bar_height_design_px, dpi);
            SetWindowPos(
                bar,
                HWND_TOPMOST,
                area.left,
                area.top,
                area.right - area.left,
                bar_h,
                SWP_NOACTIVATE,
            );
            let dock_w = dock_width(PINNED.len(), 56, 8, dpi);
            let dock_h = scale_for_dpi(64, dpi);
            SetWindowPos(
                dock,
                HWND_TOPMOST,
                area.left + (area.right - area.left - dock_w) / 2,
                area.bottom - dock_h - scale_for_dpi(8, dpi),
                dock_w,
                dock_h,
                SWP_NOACTIVATE,
            );
            InvalidateRect(dock, null_mut(), 1);
        }
    }

    fn registered_path(id: &str) -> Option<String> {
        let app = REGISTERED_APPS.iter().find(|a| a.id == id)?;
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?;
        resolve_app(dir, app).map(|p| p.to_string_lossy().into_owned())
    }

    fn launch_registered(id: &str) {
        match registered_path(id) {
            Some(path) => launch(&path),
            None => log(
                LogLevel::Warn,
                "MACWIN Files not found next to desktop executable; build the workspace or place macwin-files.exe beside macwin-desktop.exe",
            ),
        }
    }

    static SETTINGS: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();

    fn settings() -> Settings {
        *SETTINGS.get_or_init(load_settings)
    }

    fn load_settings() -> Settings {
        // Per-user, reversible: delete %APPDATA%\MACWIN\settings.toml to reset.
        if let Ok(appdata) = std::env::var("APPDATA") {
            let path = std::path::PathBuf::from(appdata)
                .join("MACWIN")
                .join("settings.toml");
            if let Ok(text) = std::fs::read_to_string(&path) {
                return parse_settings(&text);
            }
        }
        Settings::default()
    }

    fn toggle_panel(which: HWND) {
        unsafe {
            // ShowWindow return tells previous visibility; use it as toggle.
            let was_visible = ShowWindow(which, SW_HIDE) != 0;
            if was_visible {
                restore_foreground();
            } else {
                STATE.lock().unwrap().prev_foreground = GetForegroundWindow();
                ShowWindow(which, SW_SHOWNORMAL);
                SetForegroundWindow(which);
                InvalidateRect(which, null_mut(), 1);
            }
        }
    }

    fn restore_foreground() {
        let prev = STATE.lock().unwrap().prev_foreground;
        if !prev.is_null() {
            unsafe { SetForegroundWindow(prev) };
        }
    }

    fn paint_text(hwnd: HWND, draw: impl FnOnce(windows_sys::Win32::Graphics::Gdi::HDC, RECT)) {
        unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if hdc.is_null() {
                return;
            }
            // Opaque dark surface: predictable on old iGPUs, no glass cost.
            let brush = CreateSolidBrush(0x00202020);
            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            FillRect(hdc, &rect, brush);
            DeleteObject(brush as _);
            SetBkMode(hdc, TRANSPARENT as i32);
            SetTextColor(hdc, 0x00F0F0F0);
            draw(hdc, rect);
            EndPaint(hwnd, &ps);
        }
    }

    fn draw_line(
        hdc: windows_sys::Win32::Graphics::Gdi::HDC,
        mut rect: RECT,
        text: &str,
        format: u32,
    ) {
        let w = wide(text);
        unsafe { DrawTextW(hdc, w.as_ptr(), -1, &mut rect, format) };
    }

    unsafe extern "system" fn bar_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_TIMER => {
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_DISPLAYCHANGE => {
                layout_windows();
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_PAINT => {
                paint_text(hwnd, |hdc, rect| {
                    let dpi = GetDpiForWindow(hwnd);
                    let pad = scale_for_dpi(12, dpi);
                    let (st, t) = now();
                    let mut left = rect;
                    left.left += pad;
                    draw_line(
                        hdc,
                        left,
                        &format!("MACWIN Lite   {}", active_window_title()),
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                    );
                    draw_line(
                        hdc,
                        rect,
                        &format!(
                            "{:04}-{:02}-{:02}  {}",
                            st.wYear,
                            st.wMonth,
                            st.wDay,
                            t.format_hh_mm()
                        ),
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                    let mut right = rect;
                    right.right -= pad;
                    draw_line(
                        hdc,
                        right,
                        &format!("{}  ⚙", battery_text()),
                        DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
                    );
                });
                0
            }
            WM_LBUTTONDOWN => {
                // Right-hand zone opens control center; elsewhere is inert.
                let x = (lp & 0xFFFF) as i16 as i32;
                let mut rect: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rect);
                if x > rect.right - scale_for_dpi(220, GetDpiForWindow(hwnd)) {
                    let control = STATE.lock().unwrap().control;
                    toggle_panel(control);
                }
                0
            }
            WM_DPICHANGED => {
                let suggested = lp as *const RECT;
                if !suggested.is_null() {
                    let r = &*suggested;
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOACTIVATE,
                    );
                }
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_CLOSE => {
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_CLOCK);
                let (dock, launcher, control) = {
                    let st = STATE.lock().unwrap();
                    (st.dock, st.launcher, st.control)
                };
                for w in [dock, launcher, control] {
                    if !w.is_null() {
                        DestroyWindow(w);
                    }
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe extern "system" fn dock_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_PAINT => {
                paint_text(hwnd, |hdc, rect| {
                    let dpi = GetDpiForWindow(hwnd);
                    let item = scale_for_dpi(56, dpi);
                    let gap = scale_for_dpi(8, dpi);
                    for (i, (name, _)) in PINNED.iter().enumerate() {
                        let x = gap + i as i32 * (item + gap);
                        let cell = RECT {
                            left: x,
                            top: 0,
                            right: x + item,
                            bottom: rect.bottom,
                        };
                        draw_line(hdc, cell, name, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    }
                });
                0
            }
            WM_LBUTTONDOWN => {
                let x = (lp & 0xFFFF) as i16 as i32;
                let dpi = GetDpiForWindow(hwnd);
                let item = scale_for_dpi(56, dpi);
                let gap = scale_for_dpi(8, dpi);
                let Some(idx) = dock_hit_test(x, item, gap, PINNED.len()) else {
                    return 0; // gap/outside click: ignore
                };
                if let Some((name, target)) = PINNED.get(idx) {
                    if *name == "Apps" {
                        let launcher = {
                            let mut st = STATE.lock().unwrap();
                            if !st.apps_scanned {
                                st.apps = scan_start_menu();
                                for app in REGISTERED_APPS {
                                    if let Some(path) = registered_path(app.id) {
                                        st.apps.push(AppEntry {
                                            name: app.name.to_string(),
                                            target: path,
                                        });
                                    }
                                }
                                dedup_apps(&mut st.apps);
                                st.apps_scanned = true;
                                log(
                                    LogLevel::Info,
                                    &format!("launcher indexed {} apps", st.apps.len()),
                                );
                            }
                            st.launcher
                        };
                        toggle_panel(launcher);
                    } else if let Some(id) = target.strip_prefix('@') {
                        launch_registered(id);
                    } else {
                        launch(target);
                    }
                }
                0
            }
            WM_CLOSE => {
                // Dock close request hides it; top bar owns shutdown.
                ShowWindow(hwnd, SW_HIDE);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe extern "system" fn panel_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        let is_launcher = STATE.lock().unwrap().launcher == hwnd;
        match msg {
            WM_PAINT => {
                paint_text(hwnd, |hdc, rect| {
                    let dpi = GetDpiForWindow(hwnd);
                    let pad = scale_for_dpi(12, dpi);
                    let line_h = scale_for_dpi(28, dpi);
                    if is_launcher {
                        let st = STATE.lock().unwrap();
                        let mut r = rect;
                        r.left += pad;
                        r.bottom = r.top + line_h;
                        draw_line(
                            hdc,
                            r,
                            &format!("Search: {}_", st.query),
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                        );
                        for (i, app) in search_apps(&st.apps, &st.query).iter().take(12).enumerate()
                        {
                            let mut row = rect;
                            row.left += pad;
                            row.top += line_h * (i as i32 + 1);
                            row.bottom = row.top + line_h;
                            let marker = if i == st.selected { "› " } else { "  " };
                            draw_line(
                                hdc,
                                row,
                                &format!("{marker}{}", app.name),
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                            );
                        }
                    } else {
                        let mut r = rect;
                        r.left += pad;
                        r.bottom = r.top + line_h;
                        draw_line(
                            hdc,
                            r,
                            &battery_text(),
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                        );
                        for (i, (name, _)) in CONTROL_SHORTCUTS.iter().enumerate() {
                            let mut row = rect;
                            row.left += pad;
                            row.top += line_h * (i as i32 + 2);
                            row.bottom = row.top + line_h;
                            draw_line(hdc, row, name, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                        }
                        let mut note = rect;
                        note.left += pad;
                        note.top += line_h * 7;
                        note.bottom = note.top + line_h * 2;
                        draw_line(
                            hdc,
                            note,
                            "Volume/brightness: use Windows settings (see research doc)",
                            DT_LEFT | DT_SINGLELINE,
                        );
                    }
                });
                0
            }
            WM_LBUTTONDOWN if !is_launcher => {
                let y = ((lp >> 16) & 0xFFFF) as i16 as i32;
                let line_h = scale_for_dpi(28, GetDpiForWindow(hwnd));
                let idx = (y / line_h - 2).max(0) as usize;
                if let Some((_, target)) = CONTROL_SHORTCUTS.get(idx) {
                    launch(target);
                    ShowWindow(hwnd, SW_HIDE);
                    restore_foreground();
                }
                0
            }
            WM_CHAR if is_launcher => {
                let ch = char::from_u32(wp as u32).unwrap_or('\0');
                let mut st = STATE.lock().unwrap();
                match ch {
                    '\u{8}' => {
                        st.query.pop();
                        st.selected = 0;
                    }
                    c if !c.is_control() => {
                        st.query.push(c);
                        st.selected = 0;
                    }
                    _ => {}
                }
                drop(st);
                InvalidateRect(hwnd, null_mut(), 1);
                0
            }
            WM_KEYDOWN if is_launcher => {
                match wp as u16 {
                    // Virtual-key codes (WinUser.h): ESC, DOWN, UP, RETURN
                    0x1B => {
                        ShowWindow(hwnd, SW_HIDE);
                        restore_foreground();
                    }
                    0x28 => {
                        let mut st = STATE.lock().unwrap();
                        let count = search_apps(&st.apps, &st.query).len().min(12);
                        if count > 0 {
                            st.selected = (st.selected + 1).min(count - 1);
                        }
                        drop(st);
                        InvalidateRect(hwnd, null_mut(), 1);
                    }
                    0x26 => {
                        let mut st = STATE.lock().unwrap();
                        st.selected = st.selected.saturating_sub(1);
                        drop(st);
                        InvalidateRect(hwnd, null_mut(), 1);
                    }
                    0x0D => {
                        let target = {
                            let st = STATE.lock().unwrap();
                            search_apps(&st.apps, &st.query)
                                .get(st.selected)
                                .map(|a| a.target.clone())
                        };
                        if let Some(target) = target {
                            launch(&target);
                            ShowWindow(hwnd, SW_HIDE);
                        }
                    }
                    _ => {}
                }
                0
            }
            WM_GETMINMAXINFO => {
                let info = lp as *mut MINMAXINFO;
                if !info.is_null() {
                    let dpi = GetDpiForWindow(hwnd);
                    (*info).ptMinTrackSize.x = scale_for_dpi(280, dpi);
                    (*info).ptMinTrackSize.y = scale_for_dpi(200, dpi);
                }
                0
            }
            WM_CLOSE => {
                ShowWindow(hwnd, SW_HIDE);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
