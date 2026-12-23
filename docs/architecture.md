# MACWIN Lite Architecture

## Layers

```
┌─────────────────────────────────────────────────────────────┐
│ MACWIN Lite distribution                                    │
│                                                             │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │ MACWIN Desktop   │  │ MACWIN Apps      │                 │
│  │ Rust shell: menu │  │ Curated lightweight│                │
│  │ bar / island,    │  │ Rust applications │                 │
│  │ dock, launcher,  │  │ (adopted, modified│                 │
│  │ window integration│ │ or built by us)  │                 │
│  └──────────────────┘  └──────────────────┘                 │
│  ┌────────────────────────────────────────┐                 │
│  │ MACWIN Core & Integration              │                 │
│  │ Shared settings · startup · themes ·   │                 │
│  │ app associations · recovery            │                 │
│  └────────────────────────────────────────┘                 │
│  ┌────────────────────────────────────────┐                 │
│  │ Windows configuration profiles         │                 │
│  │ Documented, reversible manifests with  │                 │
│  │ audit log and rollback                 │                 │
│  └────────────────────────────────────────┘                 │
├─────────────────────────────────────────────────────────────┤
│ Windows 11 foundation (user's legitimate installation)      │
│ Kernel · drivers · Win32 · security · networking ·          │
│ Windows Update · recovery                                   │
└─────────────────────────────────────────────────────────────┘
```

## Core rules

1. **Windows stays Windows.** Kernel, drivers, Win32 compatibility,
   Defender/Windows Security, Windows Update, UAC and recovery are preserved.
2. **One shell owner.** Exactly one component owns the dock/taskbar, search
   and launcher roles at a time. Candidate components that overlap must have
   overlapping features disabled, or not be combined. The shell owner has
   **not** been selected yet (see ADR-0002).
3. **Reuse before rebuild.** Strong existing Rust projects are evaluated
   first; we develop a replacement only when existing options fail our
   requirements (see ADR-0004).
4. **Everything reversible.** Every configuration change records the prior
   value and can be rolled back per component.
5. **No remote-script execution.** Installation never downloads and executes
   unreviewed code. Components are pinned to reviewed versions with recorded
   source and license.
6. **Evidence over claims.** Build, test and runtime status are reported
   separately. Benchmarks record hardware, Windows build, tool versions and
   raw results. No invented numbers.

## Component integration pipeline

Discover → Inspect → Evaluate → Test → Decide → Integrate

Only components that pass the quality gates in ADR-0004 enter the MACWIN
release manifest (`components/registry.toml`).

## Distribution

Installer + configuration applied on top of the user's own legitimate
Windows 11. No modified Windows ISO, no Microsoft binaries redistributed
(see ADR-0001).
