# MACWIN Lite Roadmap

| Stage | Outcome | Exit criteria | Do not do yet |
|---|---|---|---|
| 0 — Inventory & Foundation | Repository foundation, architecture, component registry, license registry, CI | Scope, risks and safety boundaries documented; registries in place | No debloat execution; no Explorer replacement |
| 1 — Prototype | Minimal Rust desktop prototype; configuration manifest format; backup/restore plan | Reproducible CI build on Windows runner; prototype launches and exits safely as an ordinary application | No destructive image servicing; no shell registry takeover |
| 2 — Desktop | Menu bar/island, dock, launcher, clock, native app launching; shell-owner decision from VM evaluation | Stable in VM; DPI and multi-monitor checks; recovery path tested | No shell takeover on physical hardware before VM pass |
| 3 — Apps | Selected Rust apps integrated with unified settings and defaults | Each candidate tested, licensed, benchmarked and documented | No bulk install of catalog items |
| 4 — Windows profiles | Standard and optional Ultra Lite configuration manifests | VM tests; update/recovery/security/driver checks pass | No disabling Defender/UAC; no blind service removal |
| 5 — Release | Installer, documentation, compatibility matrix, recovery guide | Repeatable build; rollback verified; release notes complete | No unsupported compatibility claims |

## First practical milestone — MACWIN Foundation 0.1

- [x] Inspect repository and establish foundation (Phase 0)
- [ ] Inventory target hardware (requires physical access — outstanding)
- [x] Component evaluation registry created
- [ ] Reproducible, non-destructive configuration manifest format (Stage 1)
- [ ] Minimal Rust desktop prototype as an ordinary application (Stage 1)

## Testing status

Actual Windows runtime testing and target-hardware testing are
**outstanding**. CI compilation on GitHub-hosted Windows runners is not a
substitute for runtime or hardware testing. See `docs/testing.md`.
