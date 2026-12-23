# MACWIN Lite

**Windows compatibility. Rust engineering. A redesigned desktop. Lightweight by design.**

MACWIN Lite is a heavily customized Windows 11 distribution with a completely
redesigned, Rust-powered desktop and an integrated collection of lightweight
applications. Windows remains the underlying operating system.

MACWIN Lite is the whole distribution and ecosystem — not one standalone
utility. The desktop shell, Rust applications, Windows configuration and build
pipeline are separate cooperating layers.

## Target hardware

- Older Intel Core i3 / i5
- 4–8 GB RAM
- HDD or SSD
- Integrated graphics

## Distribution model

MACWIN Lite is delivered as an installer plus documented, reversible
configuration applied on top of the user's own legitimate Windows 11
installation. This project does **not** redistribute Microsoft Windows, a
modified Windows ISO, or Microsoft binaries. Users supply legitimate Windows
installation media and licensing.

## Non-negotiable safety boundaries

- Preserve Microsoft Defender, Windows Security, Windows Update, UAC,
  drivers, networking, audio, recovery and Win32 compatibility.
- No blind service disabling, no irreversible component removal by default.
- No unreviewed remote scripts. Nothing in this project pipes a downloaded
  script into a shell.
- No Explorer/shell replacement before a tested recovery path exists.
- Customized setups are tested in a VM before physical installation.
- Every configuration change is documented, auditable and reversible.

## Current status: Phase 0 — Foundation

This repository currently contains project definition, architecture,
roadmap, component evaluation and licensing registries, and CI scaffolding.

**Not yet done, and not claimed:**

- No desktop shell has been selected. PixelPerch, WinRust components and a
  MACWIN-built shell are all candidates under evaluation; none is the
  designated shell owner.
- No Windows runtime testing has been performed.
- No target-hardware testing or benchmarking has been performed. Any
  performance figures quoted for third-party components are those projects'
  own measurements, not ours.
- No debloating scripts, Explorer replacement or ISO building exist here,
  by design.

## Repository layout

| Path | Purpose |
|---|---|
| `docs/` | Architecture, roadmap, compatibility, testing, decision records |
| `components/` | Component evaluation registry (evidence-based verdicts) |
| `desktop/` | MACWIN Rust desktop work (prototype stage, ordinary app first) |
| `apps/` | MACWIN's own lightweight Rust applications |
| `config/` | Reversible Windows configuration profile manifests |
| `installer/` | Packaging for the on-top-of-Windows installer |
| `.github/workflows/` | Windows CI (build/test on GitHub-hosted Windows runners) |

## License

Project license to be decided by the maintainer before first release.
Third-party components keep their own licenses; see
`docs/third-party-licenses.md`.

## Current status (Phase 2.5, 2026-12-23)

Implemented: top bar, dock, launcher, control-center shortcuts in one
Rust/Win32 process; Explorer remains the shell. CI-verified: formatting,
unit tests, release build, startup smoke test on windows-latest.
**Not yet verified:** GUI appearance/behavior, DPI/multi-monitor, and
performance on target hardware — see docs/windows-testing-checklist.md.
No performance figures are claimed. Next: docs/readiness-plan.md.

Field validation: see docs/field-test-quickstart.md
