//! Windows runtime smoke test. Runs for real on GitHub Actions
//! windows-latest during `cargo test --workspace`: launches the desktop
//! binary, lets it create its windows and run its message loop briefly,
//! then terminates it. This proves startup does not crash on Windows;
//! it does NOT prove visual correctness, DPI behavior or performance.
//! On non-Windows this test is a no-op.
#[cfg(windows)]
#[test]
fn desktop_starts_and_stays_alive() {
    let exe = env!("CARGO_BIN_EXE_macwin-desktop");
    let mut child = std::process::Command::new(exe)
        .spawn()
        .expect("spawn macwin-desktop");
    std::thread::sleep(std::time::Duration::from_secs(3));
    match child.try_wait().expect("try_wait") {
        None => {
            child.kill().expect("kill");
            let _ = child.wait();
        }
        Some(status) => panic!("macwin-desktop exited early with {status}"),
    }
}

#[cfg(not(windows))]
#[test]
fn desktop_smoke_requires_windows() {
    // Intentionally empty: see module docs.
}
