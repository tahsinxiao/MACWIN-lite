# Candidate Audit — Phase 1 Source-Level Investigation

Method: shallow clones read in a cloud environment on 2026-12-23. No
binaries, installers or scripts were executed; no code was copied. Runtime
behavior and resource figures are **UNVERIFIED** unless stated. All verdicts
remain **UNDECIDED**; Explorer remains **KEEP_DEFAULT** (ADR-0002/0004).

## PixelPerch (Rover1218/PixelPerch @ 16e877e)

- Single Rust binary, ~68.8k LOC, 203 files: island, dock/taskbar
  replacement, launcher/search, control-center-like panels, notifications,
  music, calendar, clipboard, task manager, file preview, converters,
  self-update, own installer. Overlap with the planned MACWIN platform is
  near-total; it does not provide a file manager.
- Maturity: created 2026-12-07, v1.4.0, ~548 commits, 1,245 unit tests —
  strong tests, very high churn, no Windows build/test CI found.
- License: MIT. Bundled `.msix`/`.cer` binary provenance UNVERIFIED.
- Dependencies: lean — 6 direct (`windows` 0.101 with a very large feature
  surface, serde, toml, chrono); 84 lockfile packages; size-optimized
  release profile.
- Security-sensitive: no shell replacement (hides Explorer taskbar via
  `ShowWindow`, restores after; crash-while-hidden behavior UNVERIFIED);
  autostart Run key only; no services/scheduled tasks. **Highest concern:
  installs its certificate into the LocalMachine TrustedPeople store** for
  notification package identity (admin once, removed on uninstall).
  Low-level keyboard hooks and WinEvent hooks present (purpose appears to
  be hotkeys/tracking; line-level hook audit not done). Network: signed
  self-update from GitHub (signature verified in code), weather, wallpapers,
  calendar links. No telemetry endpoint found by grep (absence ≠ proof).
- Resources: upstream reports ~25–43 MB idle (their machine) — UNVERIFIED
  by us; private bytes matter on 4 GB.
- Integration: adopting as-is effectively makes it the shell owner;
  extracting only the dock from a 68k-LOC monolith is high complexity.

## WinRust (HuhDept/WinRust @ 883b2a7)

- Cargo workspace, ~162k LOC: topbar, rust-explorer, rs-shell, rust-search
  (NTFS), task manager, settings, debloat, purge, wallpaper, photo viewer,
  disk tools, admin installer embedding all components. Effectively a
  competing distribution layer; overlap near-total.
- Maturity: created 2026-11-17, v0.8.8 pre-1.0, extreme churn,
  1,460 tests, CI present, releases unsigned.
- License: MIT OR Apache-2.0 consistently. Repository also carries an
  AI-training refusal statement; its interaction with the license grant is
  UNVERIFIED and needs review before any code reuse. No code copied.
- Dependencies: lean direct deps (`windows`/`windows-sys`, ed25519, rhai,
  zip…); 422 lockfile packages.
- Security-sensitive (opt-in per component, admin installer): Winlogon
  `Shell` replacement, HKLM `AutoRestartShell=0`, disables WSearch and
  blocks SearchHost via IFEO, IFEO redirects for taskmgr, service trimming,
  debloat (telemetry/Copilot/policy, optional Defender exclusions, VBS off),
  **irreversible purge** of Store apps/tasks, SYSTEM scheduled-task
  auto-updater (Ed25519-signed manifest — good design), Rhai community mods
  that can run arbitrary commands. Journaling/rollback present except purge;
  correctness UNVERIFIED. Several defaults conflict with ADR-0003.
- Resources: multiple always-on processes + indexing; 4 GB/HDD cost
  UNVERIFIED and is the key unknown.

## RustyFiles (gelenmedya/rustyfiles @ 42d0328) — provisional

- Identity verified from the repo itself (LICENSE copyright Özer Güzel,
  PRIVACY.md/README point to gelenmedya/rustyfiles); maintainer confirmation
  that this is the intended project still pending. Original
  `robin-hu/rusty-files` URL 404s.
- Far broader than a file manager: 19 workspace crates incl. launcher,
  glass/dock, shell watchdog, Open/Save dialog replacement, media player,
  LAN transfer, converter, elevation helper. Overlaps shell/dock/launcher
  roles, not just file management.
- Maturity: created 2026-11-07, v1.3.4-beta.1, ~1,322 open issues, strong
  CI/fuzz/test signals, extreme scope growth.
- License: MIT; mixed dependency licenses — full inventory required.
- Dependencies: heavy — 1,075 lockfile packages, GPUI via their own fork
  (~20 patched crates), `windows` 0.62 with ~90 features, git dependencies,
  vendored Velopack. Forking/maintaining is a major commitment.
- Security-sensitive: opt-in experimental shell takeover via HKCU Winlogon
  `Shell` + watchdog (well-designed, still ADR-0003-conflicting until
  VM-tested), default-file-manager and dialog replacement, keyboard hooks,
  own tray/taskbar hosting, background-resident by default, drive name
  index, 2-hourly auto-update, add-on downloads (SHA-256 pinned).
  Installer unsigned. Benchmarks are on Ryzen 9800X3D/32 GB/NVMe — not
  transferable to MACWIN targets.

## Other candidates (discovery only)

- Arke (Koimsurai/Arke): Rust+GPUI file explorer; AGPL-3.0 likely blocks
  adoption. Spacedrive: mature, heavier concept, GPL-3.0 (UNVERIFIED).
  Sigma File Manager: Tauri/webview, GPL-3.0 (UNVERIFIED), footprint
  questionable for 4 GB.

## Conclusion

All three main candidates are young, fast-moving, and broader than the
single roles originally envisaged; each overlaps most of the MACWIN platform
and each carries at least one ADR-0003-sensitive mechanism (certificate
trust store, shell/Search/service changes, shell takeover). None has been
runtime-tested by us. **All remain UNDECIDED.** Next evidence step for each:
VM evaluation on a target-class profile measuring idle RAM/CPU, crash and
uninstall/rollback behavior — before any ADOPT/MODIFY decision.
