# App Ecosystem — Phase 3

## Category audit (summary)
| Category | Value | Windows built-in | Decision |
|---|---|---|---|
| File manager | High, daily use | Explorer (heavy, shell-coupled) | Build own MVP (below); candidates UNDECIDED (rustyfiles audit: 1075 deps, shell takeover) |
| Text editor | Medium | Notepad (now tabbed, adequate) | Defer |
| Image viewer | Medium | Photos (heavy) | Later candidate |
| Settings utility | Medium | Windows Settings | Defer to Phase 3.5 |
| Others | — | — | Only with measured gap |

No third-party code adopted; licenses unchanged (docs/third-party-licenses.md).

## Architecture
Apps are independent crates under apps/, reuse macwin-core, native Win32,
no IPC/plugin system, independently launchable, Explorer untouched.
Desktop integration (dock/launcher registration) is Phase 3.5.

## First app: MACWIN Files (apps/macwin-files)
Read-only MVP: folder listing (dirs first, capped at 1000, truncation
shown), sizes, keyboard/mouse navigation, open files via Windows
associations, Backspace to parent. No delete/move/rename, no indexing,
no network/telemetry. Measure with scripts/measure.ps1 -ProcessName
macwin-files (method only; no results yet).
Status: implemented; CI-verified when PR CI passes; GUI/hardware unverified.
Manual checklist: launch, navigate, open file/folder, large folder,
inaccessible folder, DPI scaling, close cleanly.

## Phase 3.5 integration
Explicit registration in macwin-core (REGISTERED_APPS). Discovery: same
directory as macwin-desktop.exe, then apps/ subfolder; no absolute paths.
Missing app: dock click logs a useful warning, nothing breaks. Dock keeps
Files (Explorer) and adds MACWIN Files beside it; launcher lists it when
discovered, deduplicated. Shared settings v1 at
%APPDATA%\MACWIN\settings.toml (version, animations_enabled,
top_bar_height_design_px); missing/invalid values fall back to defaults;
delete file to reset. No registry/IPC/services/autostart.
Status: implemented + unit-tested; GUI behavior unverified on real Windows.
Manual test: build workspace, run desktop, click MACWIN Files in dock,
search it in launcher, remove exe and confirm graceful warning, edit
settings height and restart, delete settings and confirm defaults.
