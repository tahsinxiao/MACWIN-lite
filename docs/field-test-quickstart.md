# Field-Test Quickstart — Acer Aspire E1-572

PowerShell, repo root. No admin needed. Explorer and WinRust untouched;
MACWIN runs as an ordinary app beside them.

## Build
```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --workspace --release
```
Binaries: `target\release\macwin-desktop.exe` and
`target\release\macwin-files.exe` (side by side = discovery works).

## A — Baseline (before MACWIN starts)
```powershell
.\scripts\capture-validation.ps1 -OutputDir .\validation -Label baseline
.\scripts\measure.ps1 -ProcessName explorer -Samples 30 -IntervalSeconds 10 -OutFile .\validation\measure-explorer-baseline.csv
```

## B — MACWIN running
```powershell
.\target\release\macwin-desktop.exe
.\scripts\capture-validation.ps1 -OutputDir .\validation -Label macwin-running
.\scripts\measure.ps1 -ProcessName macwin-desktop -Samples 30 -IntervalSeconds 10 -OutFile .\validation\measure-macwin-desktop.csv
.\scripts\measure.ps1 -ProcessName macwin-files -Samples 30 -IntervalSeconds 10 -OutFile .\validation\measure-macwin-files.csv
```
Then dock/launcher/Files/keyboard/DPI/battery checks
(docs/windows-validation-guide.md).

## C — MACWIN closed
Close the top bar, confirm Explorer/WinRust still usable:
```powershell
.\scripts\capture-validation.ps1 -OutputDir .\validation -Label after-close
```

## Evidence rules
Outputs land in `.\validation\` (capture-*.json, measure-*.csv).
Never edit original captures — copy them before analysis. Record
failures verbatim (error text, time, stage A/B/C) in a copy of
docs/validation-results-template.md. Labels allow letters, digits,
`.`, `_`, `-` only. No result is a performance claim until measured.
