# ADR-0006: Single-process desktop for Phase 2

Status: Accepted for Phase 2 (2026-12-23)

## Context

Top bar, dock, launcher and control center need shared state (app index,
panels) and must stay resident. Alternatives: monolith (PixelPerch model),
many helpers (WinRust model), hybrid (platform-architecture proposal).

## Decision

One process owns bar + dock + launcher + control center. File manager and
settings remain future separate, on-demand processes. No IPC, services or
background helpers are introduced; if a future component needs IPC, that is
a new ADR with maintainer approval.

## Consequences

- Lowest idle footprint on 4 GB systems; no IPC complexity or attack surface.
- A crash closes the whole MACWIN surface — acceptable while Explorer
  remains the shell and fallback (ADR-0003). Crash recovery/watchdog is
  only revisited if shell roles ever expand.
- Rendering stays GDI/opaque in Phase 2; Direct2D glass is a later,
  measured decision (see windows-api-research.md).
