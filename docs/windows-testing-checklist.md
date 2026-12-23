# Windows Validation Checklist

Automated CI (windows-latest) verifies: formatting, unit tests, release
build, registry TOML, and a 3-second startup smoke test. **CI does not
verify GUI correctness.** Everything below requires a real Windows 11
VM or physical PC, ideally target-class (older i3/i5, 4 GB and 8 GB,
HDD and SATA SSD). Record hardware, Windows build, and results in
docs/compatibility.md. No item is checked until actually run.

## Startup / shutdown
- [ ] macwin-desktop.exe starts; top bar + dock appear; Explorer/taskbar unaffected
- [ ] Closing top bar exits cleanly; no leftover processes; Windows unchanged
- [ ] Killing the process leaves Windows fully usable (fallback)

## Top bar / dock / launcher / control center
- [ ] Clock/date correct, updates each minute; active window title follows focus
- [ ] Battery shows real % on laptop; "—" on desktop/no battery; charging state
- [ ] Dock items launch Files/Notepad/Calc/Settings; gap clicks do nothing
- [ ] Launcher opens, search filters, arrows/Enter/Esc work, app launches
- [ ] Control center shortcuts open correct Windows Settings pages
- [ ] Bar/dock never steal focus; panels restore previous foreground on close/Esc/launch

## Display
- [ ] 100%/125%/150% scaling: bar, dock, panels sized/positioned correctly
- [ ] Resolution change and monitor plug/unplug: bar/dock reposition
- [ ] Multi-monitor: known limitation — primary work area only (document behavior)

## Performance (docs/measurement-plan.md + scripts/measure.ps1)
- [ ] Idle working set/private bytes, 5 min, 3 runs, median reported
- [ ] Idle CPU ~0; no disk activity at idle
- [ ] Startup time; launcher first-open scan time on HDD
- [ ] Compare against budget targets; record misses honestly

## Compatibility / recovery
- [ ] Elevated (admin) apps, UAC prompts, fullscreen apps behave normally
- [ ] Defender/Update/UAC/recovery untouched (nothing to uninstall — delete exe)
- [ ] Error paths: missing apps, inaccessible Start Menu folders degrade gracefully
