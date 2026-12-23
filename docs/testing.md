# Testing Status and Protocol

## Current status (2026-12-23)

- Windows runtime testing: **not performed**
- VM integration testing: **not performed**
- Target-hardware testing/benchmarking: **not performed**
- CI compilation on GitHub-hosted Windows runners: configured in Phase 0;
  proves compilation/unit tests only (ADR-0005)

The maintainer currently works from an iPhone. Runtime and hardware testing
require a Windows PC or VM and remain outstanding until then.

## Protocol for future tests

Record for every test: hardware, Windows build, component versions/commits,
profile applied, raw results, and rollback outcome. Report build, test and
runtime status separately. Never publish benchmark numbers that were not
observed under recorded conditions.

Order of testing: VM first, then spare/physical target-class hardware.
Verify after each profile: Defender, Windows Update, UAC, drivers,
networking, audio, recovery/restore points, and per-component rollback.
