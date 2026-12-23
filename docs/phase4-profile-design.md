# Phase 4 Profile Design — planning only (Phase 3.75)

No tweaks are applied by this document. Standard and Ultra Lite are
proposed as reversible configuration manifests over a stock Windows 11
baseline.

## Manifest structure (per tweak)
- id, profile (standard/ultra-lite), category
- rationale + expected benefit (measured or clearly labeled unmeasured)
- exact mechanism (documented Windows setting/API preferred)
- compatibility (Windows builds, hardware, laptop/desktop)
- security/recovery impact (must not weaken Defender/UAC/Update/recovery)
- apply steps + inverse rollback steps, both auditable
- validation criteria (how we prove it helped and broke nothing)

## Rules
- Baseline = untouched Windows; every deviation is a manifest entry.
- Standard: conservative, broadly compatible. Ultra Lite: opt-in,
  stronger, each entry individually toggleable.
- No silent service disabling, no irreversible changes, no remote scripts.
- Rollback = apply inverse manifest; test rollback in VM before release.

## Dependencies and risks
- Depends on: real-Windows validation (Phase 3.75 session), settings
  system maturity, VM snapshot testing, project licensing decision.
- Risks: Windows Update resetting settings, OEM/driver variance,
  support burden, perceived "debloat" harm. Mitigate with small manifest,
  evidence per tweak, and honest labeling.
