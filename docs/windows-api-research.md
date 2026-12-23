# Windows API Research — Phase 2

Sources: Microsoft Learn Win32 documentation (learn.microsoft.com/windows/win32)
for each API named; candidate source audits in docs/candidate-audit.md.
Documented facts vs assumptions are distinguished; runtime behavior on
target hardware is UNVERIFIED until VM/physical testing.

| Need | API (documented) | Rust binding | Permissions | Hardware/failure notes |
|---|---|---|---|---|
| Window creation/messages | RegisterClassW, CreateWindowExW, GetMessageW | windows-sys Win32_UI_WindowsAndMessaging | None (same desktop) | Standard since Win32; failure reported via GetLastError |
| Work area | SystemParametersInfoW(SPI_GETWORKAREA) | same | None | Primary monitor; multi-monitor needs EnumDisplayMonitors + GetMonitorInfoW (deferred) |
| DPI | SetProcessDpiAwarenessContext (per-monitor v2), GetDpiForWindow, WM_DPICHANGED | Win32_UI_HiDpi | None | Win10 1607+ for PMv2; older falls back to system scaling |
| Clock/date | GetLocalTime | Win32_System_SystemInformation | None | 1 s timer; no polling beyond tick |
| Battery | GetSystemPowerStatus | Win32_System_Power | None | Desktops report no battery (flag 128); percent 255 = unknown — UI shows "—", never invented |
| Active window title | GetForegroundWindow + GetWindowTextW | WindowsAndMessaging | Same integrity level; elevated windows may return empty | No hooks in Phase 2 (hooks are security-sensitive; own review required) |
| Launching | ShellExecuteW ("open") | Win32_UI_Shell | User context; UAC prompts are Windows' own | Returns ≤32 on failure (documented legacy contract); respects associations and ms-settings: URIs |
| App list | Start Menu .lnk scan (filesystem) | std::fs | Read user+common Start Menu | Scanned once on first launcher open, cached; no continuous indexing. Store/UWP apps without .lnk are missed — known limitation |
| Volume/mute | Core Audio COM (IMMDeviceEnumerator, IAudioEndpointVolume) | windows crate or raw COM | None | DEFERRED: COM surface + device-change notifications need design + approval; control center links to Windows Sound settings instead of faking it |
| Brightness | WMI WmiMonitorBrightness / Dxva2 SetMonitorBrightness | — | Varies | NOT guaranteed: laptops vs external monitors differ, many drivers expose nothing. DEFERRED; link to Display settings |
| Wi-Fi/network | WlanAPI (WlanEnumInterfaces etc.) / GetAdaptersAddresses | — | Location permission may gate SSID on newer Windows | DEFERRED: read-only status first if adopted; link to Network settings for now |
| Notifications | WinRT UserNotificationListener | windows crate (WinRT) | Package identity + user consent | DEFERRED per ADR/platform proposal; candidate audit shows cert-store cost |
| Rendering | GDI now; Direct2D/DirectWrite later | Win32_Graphics_Gdi | None | GDI opaque rendering is driver-independent; D2D glass needs WARP fallback + measurement on Intel iGPU |

## Decisions from research

- Event/message-driven only; the single 1 s timer is the clock.
- No hooks, no WinRT, no COM, no services, no IPC in Phase 2 (ADR-0006).
- Controls that cannot be supported reliably (volume, brightness, Wi-Fi)
  are honest shortcuts to the relevant Windows Settings page, labeled as
  such in the UI — never fake sliders.
