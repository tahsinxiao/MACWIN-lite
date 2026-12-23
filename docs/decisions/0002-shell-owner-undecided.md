# ADR-0002: Shell owner not yet selected

Status: Accepted — decision deliberately deferred (2026-12-23)

## Context

Three candidate directions overlap on dock/taskbar, search and launcher
roles: PixelPerch (Dynamic Island + glass dock), WinRust components (bar,
search, Explorer replacement) and a MACWIN-built Rust shell. All candidate
projects are young, and none has been tested by us on Windows or target
hardware.

## Decision

No shell owner is selected in Phase 0. Candidates are evaluated in a VM
against the gates in ADR-0004 (license, maturity, reversibility, measured
RAM/CPU on target-class hardware, recovery behaviour). Exactly one component
will own the shell roles; overlapping features in other components stay
disabled.

## Consequences

- Desktop work in Stage 1 is a prototype as an ordinary application, with
  Explorer untouched.
- No component is marketed as "the MACWIN shell" until the evaluation record
  exists in `components/registry.toml`.
