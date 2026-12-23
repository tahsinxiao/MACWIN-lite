# Rust on Windows: Implementation Approach (Phase 1)

Status: adopted for the Phase 1 prototype; revisit before Stage 2.

## windows-sys vs windows crate

| | `windows-sys` (chosen) | `windows` |
|---|---|---|
| Style | Raw Win32 FFI bindings, C-like | Idiomatic projections, COM/WinRT support |
| Footprint | Small; feature-gated per API area | Large feature surface; heavier compile times |
| Safety | Unsafe calls; we wrap carefully | Safer wrappers for COM/WinRT |
| Fit | Shell/desktop Win32 work: windows, GDI/D2D, shell APIs | Needed if/when we use WinRT (notifications, media) |

Decision: **windows-sys** for the desktop prototype and core shell work —
minimal dependency footprint matters on 4 GB target hardware, and our needs
are classic Win32. If a future component needs WinRT (e.g. notification
listener), that component may add the `windows` crate locally; the workspace
does not standardize on it. Both candidate projects audited in Phase 1 use
the `windows` crate heavily, which is part of their compile/binary weight.

## Rendering: GDI first, Direct2D/DirectWrite later

- Phase 1 uses **GDI** (`DrawTextW`, system brushes): zero setup, works on
  any Intel iGPU/driver, no device-loss handling.
- The redesigned desktop (glass, animation, crisp text) will need
  **Direct2D + DirectWrite** with a software fallback (WARP) for old iGPUs.
  That is Stage 2 work, gated on VM testing on target-class graphics.
  PixelPerch and WinRust both render with Direct2D — evidence it is viable,
  not evidence of performance on our target hardware (UNVERIFIED).

## DPI and multi-monitor

- Per-monitor DPI awareness v2 set at startup
  (`SetProcessDpiAwarenessContext`); layout scaled via `GetDpiForWindow`.
- Future: handle `WM_DPICHANGED`, enumerate monitors
  (`EnumDisplayMonitors`), one top bar per monitor or primary-only —
  decision deferred to Stage 2 VM tests.

## Application launching, window tracking

- Launching: `ShellExecuteW` for documents/apps (respects associations),
  `CreateProcessW` where we need the process handle. Not implemented in
  Phase 1; no launching happens yet.
- Window tracking (dock/taskbar roles): `EnumWindows` +
  `SetWinEventHook` (foreground/create/destroy) is the standard approach —
  both audited candidates use it. Hooks are security-sensitive (they observe
  other windows); any MACWIN use gets its own ADR and review.

## IPC

No IPC in Phase 1 (single process). Proposal in
`docs/platform-architecture.md`: named pipes with a small versioned message
protocol between shell and components; no COM, no sockets by default.

## Resource discipline

- One direct dependency (`windows-sys`, feature-gated) plus our own
  `macwin-core`. No async runtime, no webview, no Electron.
- Release profile: `opt-level="s"`, thin LTO, stripped. `panic="abort"`
  deferred until crash-recovery design is settled.
- Idle behavior: message-driven; the only timer is the 1 s clock tick.
  No polling loops, no background indexing.

## Explorer fallback

The prototype is an ordinary application: Explorer keeps running, the
taskbar is untouched, no registry values are written. Closing the window
(or killing the process) leaves the system exactly as it was. This remains
the rule until ADR-0002's shell-owner evaluation and a tested recovery path
exist (ADR-0003).
