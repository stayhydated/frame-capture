#![cfg(feature = "cli")]

use std::process::Command;

#[test]
fn invalid_output_fails_before_launching_the_host() {
    let dir = tempfile::tempdir().unwrap();
    let missing_host = dir.path().join("absent-host");
    for output in ["movie.png", "movie.mp4/", "movie.mp4/."] {
        let result = Command::new(env!("CARGO_BIN_EXE_frame-capture-video"))
            .current_dir(dir.path())
            .args(["--frames", "1", "--output", output, "--"])
            .arg(&missing_host)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success());
        assert!(stderr.contains("video output must end in .mp4"), "{stderr}");
    }
}
