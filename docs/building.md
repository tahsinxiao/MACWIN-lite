# Building and Testing MACWIN Lite

## Requirements

- Stable Rust (MSVC toolchain on Windows): https://rust-lang.org/install
- Windows 11 for running the desktop prototype (GUI runtime is Windows-only)

## Commands

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace --release
.\target\release\macwin-desktop.exe
```

The prototype opens an ordinary window with a live clock in a top-bar band.
Close it like any app; Explorer and the taskbar are untouched.

## CI

GitHub Actions (`windows-latest`) validates the component registry TOML,
checks formatting, runs unit tests and builds the release workspace.
**CI success proves compilation and unit tests only.** It does not prove
GUI behavior, performance, or compatibility on target hardware
(older i3/i5, 4–8 GB RAM, HDD/SATA SSD, Intel iGPU). Runtime and hardware
validation remain outstanding until VM/physical testing (ADR-0005,
`docs/testing.md`).
