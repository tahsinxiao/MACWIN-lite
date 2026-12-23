# Future Component Integration Interfaces

Status: interface definitions for planning. None of these components is
implemented yet, and no IPC transport is adopted (named pipes remain a
proposal requiring maintainer approval — see platform-architecture.md).

Common rules for every component:

- Reports errors as `macwin_core::ComponentError` (stable code + message);
  never panics across the boundary.
- Logs via the structured format in macwin-core; no telemetry.
- Reads shared configuration through `DesktopConfig`-style typed values;
  file format/location pending maintainer decision.
- Must run correctly while Explorer is the shell, and exit cleanly leaving
  no system state behind (ADR-0003).

| Component | Process | Inputs | Outputs / integration points |
|---|---|---|---|
| Dock | Shell | Window list (EnumWindows/WinEvent), pinned apps from config | LaunchRequest to platform launcher; window activate/minimize |
| Launcher | Shell | Keyboard, installed-app index (built on demand, cached) | LaunchRequest; recent-items list |
| Control center | Shell | System state queries (volume/network/power APIs) | User actions only; no silent system changes |
| Notifications | Shell | UNDECIDED source (WinRT listener needs maintainer approval for `windows` crate) | Toast display, action center list |
| File manager | Separate | Paths, associations, clipboard | Open-with via ShellExecuteW; default-handler changes only by explicit user action, reversible |
| Settings | Separate, on demand | DesktopConfig + Windows settings deep links | Writes MACWIN config; Windows changes only via documented, reversible entries |

Window-tracking and keyboard-hook surfaces (dock/launcher) are
security-sensitive and each requires its own review before implementation,
informed by the candidate audit findings.
