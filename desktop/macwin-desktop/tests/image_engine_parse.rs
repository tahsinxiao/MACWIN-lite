//! CI coverage for scripts/image/Build-MacwinImage.ps1 without editing
//! the workflow: windows-latest CI runs workspace tests, and this test
//! parse-checks the engine via PowerShell's own parser.
#![cfg(windows)]

#[test]
fn image_engine_parses() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root");
    let script = root.join("scripts/validate-image-engine.ps1");
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .status()
        .expect("run powershell");
    assert!(status.success(), "image engine parse check failed");
}
