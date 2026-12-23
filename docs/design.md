# MACWIN Desktop Design — Phase 2

## Layout

- **Top bar**: full work-area width, 32 design px, opaque dark surface.
  Left: MACWIN Lite + active window title. Center: date + clock (HH:MM).
  Right: battery indicator + control-center affordance (click zone).
- **Dock**: centered above the taskbar area, 64 design px tall, pinned
  items (Apps, Files, Notepad, Calc, Settings), text labels in Phase 2
  (icons are a later, measured step — icon extraction costs memory/IO).
- **Launcher**: panel above dock-left; search field, up to 12 results,
  keyboard-first (type, ↑/↓, Enter, Esc). Mouse click selection deferred.
- **Control center**: panel under top-right; battery status and honest
  shortcuts to Windows Sound/Network/Power/Display settings.

## Rules

- Opaque surfaces, no blur/glass, no animation in Phase 2: responsiveness
  on HDD/4 GB/old iGPU beats decoration. Effects return only with
  measurements (measurement-plan.md).
- All sizes in design px scaled by per-monitor DPI; minimum window sizes
  enforced; panels hide on Esc/close and never trap the user.
- Text-first indicators: never show a value Windows did not report
  (battery "—" when unknown/absent).
- Explorer, taskbar and Start remain fully available at all times.
