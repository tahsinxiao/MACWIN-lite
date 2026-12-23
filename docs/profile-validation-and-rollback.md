# Profile Validation & Rollback — Phase 4.0 design

1. Baseline: clean Windows install/VM snapshot; capture build, hardware,
   idle measurements (measure.ps1), startup timing.
2. Apply one tweak at a time in VM snapshot; verify effect; rollback;
   verify byte-for-byte setting restoration; only then combine.
3. Windows Update regression: run cumulative update with profile applied;
   confirm settings persist or are re-detected, nothing breaks servicing.
4. Hardware: Acer Aspire E1-572 (HD 4400) first; record exact RAM,
   storage, Windows build before any claim. Then 4 GB/HDD class device.
5. Benchmarks: before/after, 3 runs, median+range, same conditions;
   publish raw CSVs. No benefit claimed without this.
6. Failure recovery: profile state + backups in %APPDATA%\MACWIN\profiles\;
   rollback works without the desktop running; worst case = delete
   profile state and restore documented defaults manually; WinRE untouched
   as final fallback.

## Licensing readiness
Project LICENSE still undecided — blocker for public distribution.
Third-party obligations tracked in docs/third-party-licenses.md;
candidates remain UNDECIDED, no code adopted. Windows itself is the
user's licensed OS; no Microsoft binaries redistributed.
