# Shared Desktop Platform Architecture (Proposal)

Status: proposal for maintainer approval. Nothing here is implemented yet
beyond the Phase 1 prototype window.

## Components

| Component | Role | Process |
|---|---|---|
| Shell (top bar/island, dock) | Always-visible desktop surface, clock, window switching | One shell process |
| Launcher | App search/run, keyboard-first | In shell process (latency-critical, tiny) |
| Control center | Quick settings (volume, network, power) | In shell process, panel UI |
| Notifications | Toast mirroring/center | Shell process; WinRT listener isolated if adopted |
| File manager | Files, previews, associations | Separate process (crash isolation, heavy I/O) |
| Settings | MACWIN + Windows settings front-end | Separate process, launched on demand |
| Utilities | Monitor, capture, etc. | Separate processes, on demand |

## One process vs many — trade-offs on 4 GB RAM

- **Monolith** (PixelPerch model): lowest idle RAM (one runtime, shared
  caches), simplest IPC (none), but one crash kills the whole desktop, and
  feature creep bloats the always-resident process.
- **Many processes** (WinRust model): crash isolation and per-component
  updates, but each process carries its own runtime/working set; on 4 GB
  with HDD, several always-on helpers measurably hurt.
- **Proposed hybrid**: one lean always-on shell process (bar, dock,
  launcher, control center, notifications) + on-demand separate processes
  for file manager, settings and utilities. Nothing else stays resident.
  No SYSTEM services, no scheduled-task updaters by default.

## Shared services

- **Configuration**: one versioned TOML file per user
  (`%APPDATA%\MACWIN\config.toml`), watched for changes; components never
  write each other's sections. Registry used only where Windows requires it
  (e.g. autostart Run key), documented and reversible.
- **IPC**: named pipes (`\\.\pipe\macwin-<component>`), length-prefixed
  versioned messages, same-user ACL. No network sockets, no COM.
- **Logging/diagnostics**: structured text log per component under
  `%LOCALAPPDATA%\MACWIN\logs\`, size-capped rotation, no telemetry.
- **Crash recovery**: shell watchdog is a tiny separate process *only if*
  shell-takeover ever ships; while Explorer remains the shell, a MACWIN
  crash must simply leave Windows untouched (current Phase 1 behavior).
  Restart-on-crash with backoff; after repeated failures, stay down and log.
- **Theming**: shared design tokens (colors, radii, fonts) in macwin-core;
  opaque UI tier for 4 GB/HDD, glass effects only where measured affordable.

## Decisions requiring maintainer approval

1. Hybrid process model above.
2. Named-pipe IPC vs alternatives.
3. Whether notifications justify a WinRT dependency (`windows` crate) in
   the shell process.
4. Config location/format (TOML in AppData proposed).
