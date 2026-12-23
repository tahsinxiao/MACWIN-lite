# Real-Windows Validation Guide (Phase 3.75)

Goal: first evidence-based session on Windows 11. Nothing here is a
result; record outcomes in a copy of docs/validation-results-template.md.
CI-verified ≠ source-reviewed ≠ physically tested.

## 1. Build (on the Windows machine)
Prerequisites: Rust stable (rustup, MSVC host), Visual Studio Build Tools
(C++ workload). Then, in PowerShell from the repo root:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --workspace            # debug
cargo build --workspace --release  # release
```

Outputs land side by side, which matches desktop app discovery
(same directory as macwin-desktop.exe, then apps/ subfolder):

- `target\release\macwin-desktop.exe`
- `target\release\macwin-files.exe`

No staging copy is required for a workspace build. For a staged layout,
keep both exes in one folder (or files exe under `apps\`).

## 2. Launch
```powershell
.\target\release\macwin-files.exe            # Files alone
.\target\release\macwin-desktop.exe          # integrated desktop
```
Missing-exe fallback test: rename macwin-files.exe, click MACWIN Files
in the dock — expected: warning logged, desktop unaffected. Restore name.

## 3. Test procedure (expected → record observed)
- [ ] Startup: bar+dock appear, Explorer/taskbar normal; repeated launches; close bar = clean exit, no leftover process
- [ ] Dock: each item launches; gap clicks do nothing; MACWIN Files opens
- [ ] Launcher: Apps opens, search filters, arrows/Enter/Esc, focus restored after close/launch
- [ ] Files: navigate folders, Backspace up, open file via association, large folder truncation, inaccessible folder
- [ ] Settings: no file = defaults; valid v1 file changes bar height after restart; invalid/version≠1 = defaults; delete file = reset
- [ ] Display: 100/125/150% scaling, resolution change, monitor plug/unplug; multi-monitor = primary only (known limitation)
- [ ] Explorer fallback: kill desktop process, Windows fully usable; crash recovery = relaunch
- [ ] Battery indicator vs Windows; desktop PC shows "—"

## 4. Measure
```powershell
.\scripts\measure.ps1 -ProcessName macwin-desktop -Samples 30 -IntervalSeconds 10
.\scripts\measure.ps1 -ProcessName macwin-files -Samples 30 -IntervalSeconds 10
```
Idle 5 min after boot settle; 3 runs; report median+range. Note startup
time (stopwatch) and disk activity (Task Manager) separately — measure.ps1
captures working set/private/CPU time only, not disk or responsiveness.
No benchmark values exist until this is run.

## Field protocol (Acer Aspire E1-572, existing Tiny11 + tweaks + WinRust)
Keep each stage's captures separate; estimates are not measurements.
- A Baseline: before MACWIN starts —
  `.\scripts\capture-validation.ps1 -OutputDir .\validation -Label baseline`
  plus measure.ps1 on WinRust/explorer if present. Note taskbar/shell state.
- B MACWIN alongside: launch desktop, repeat capture with
  `-Label macwin-running`; run dock/launcher/Files/keyboard/DPI/battery
  checks; measure macwin-desktop + macwin-files idle.
- C MACWIN closed: capture `-Label after-close`; confirm Explorer and the
  original environment (incl. WinRust) remain usable; note any residue.

## WinRust coexistence (potential conflicts, none assumed)
Shell ownership/Explorer interaction, taskbar visibility, focus stealing,
startup overlap, combined resource use, recovery if either fails.
Do not uninstall/disable/modify WinRust for this test. MACWIN remains an
ordinary app; closing it must leave the prior environment intact.
