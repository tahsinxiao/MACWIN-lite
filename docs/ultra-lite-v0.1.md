# MACWIN Ultra Lite v0.1 — build guide (Phase 5)

Lightweight Windows foundation, no Rust desktop integration yet.
Builds from the maintainer's own licensed Windows 11 Pro 23H2 source on
the Acer Aspire E1-572 (i5-4200U, 8 GB, 320 GB HDD, C:\MACWIN).
This repo contains tooling/manifests only — no Microsoft binaries, and
redistribution of a modified ISO requires rights we do not claim.

## Layout expected in C:\MACWIN
- install-base.wim — untouched rollback image (never modified)
- install.wim — working copy
- iso-source\ — extracted media tree (boot files, Setup, WinRE preserved)
- features.txt / capabilities.txt / apps.txt / packages.txt — DISM inventories
- logs\ — created by the engine

## Build
```powershell
# Dry-run plan (default, executes nothing):
.\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN
# Apply manifest to install.wim:
.\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN -Apply
# Then stage install.wim into iso-source\sources\ and build ISO (ADK):
.\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN -Apply -MakeIso
```
Rollback: restore install.wim from install-base.wim. Engine discards the
mount on error. Preserved: Defender, Firewall, Update, UAC, networking,
drivers, Store dependencies, WinRE, Setup/boot files. No services
disabled in v0.1; removals are provisioned-app deprovisions only.

## Acceptance criteria (not yet met — no ISO tested)
- [ ] Dry-run plan reviewed against DISM inventories
- [ ] Applied image mounts/commits cleanly, inventories diff as expected
- [ ] ISO boots in VM (UEFI + BIOS), Setup completes, WinRE reachable
- [ ] Defender/Firewall/Update/UAC/network/drivers/Store verified post-install
- [ ] Idle RAM/CPU/disk measured vs baseline on Acer (measure.ps1)
- [ ] Rollback to install-base.wim verified

## Next phases
5.1 VM install validation → 5.2 Acer bare-metal test → 5.3 Rust desktop
integration into image → 6 Standard profile + licensing/distribution
decision. Each gated on the acceptance criteria above.
