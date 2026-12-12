#![cfg(feature = "cli")]

use std::process::Command;

#[test]
fn invalid_output_fails_before_launching_the_host() {
    let dir = tempfile::tempdir().unwrap();
    let missing_host = dir.path().join("absent-host");
    std::fs::create_dir(dir.path().join("existing.mp4")).unwrap();
    for (output, expected) in [
        ("movie.png", "video output must end in .mp4"),
        ("movie.mp4/", "video output must end in .mp4"),
        ("movie.mp4/.", "video output must end in .mp4"),
        ("existing.mp4", "video output is a directory"),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_frame-capture-video"))
            .current_dir(dir.path())
            .args(["--frames", "1", "--output", output, "--"])
            .arg(&missing_host)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success());
        assert!(stderr.contains(expected), "{stderr}");
    }
}

#[cfg(unix)]
fn failed_export(dir: &std::path::Path, frames: &str, script: &str) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_frame-capture-video"))
        .current_dir(dir)
        .args(["--start-frame", "17", "--frames", frames])
        .args(["-o", "movie.mp4", "--", "sh", "-c", script])
        .output()
        .unwrap();
    assert!(!result.status.success());
    String::from_utf8(result.stderr).unwrap()
}

#[cfg(unix)]
#[test]
fn successful_host_must_write_a_png_for_the_requested_frame() {
    let dir = tempfile::tempdir().unwrap();
    for (script, expected) in [
        (":", "host did not write a capture for frame 17"),
        (
            r#"printf 'no image' > "$FRAME_CAPTURE_PATH""#,
            "host did not produce a PNG for frame 17",
        ),
        (
            r#"printf '\211PNG\r\n\032\n' > "$FRAME_CAPTURE_PATH""#,
            "decoding frame 17",
        ),
    ] {
        let stderr = failed_export(dir.path(), "1", script);
        assert!(stderr.contains(expected), "{stderr}");
        assert!(!dir.path().join("movie.mp4").exists());
    }
}

#[cfg(unix)]
#[test]
#[ignore = "requires an available H.264 encoder"]
fn missing_second_capture_cannot_reuse_the_first_or_replace_an_existing_movie() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("movie.mp4");
    std::fs::write(&output, b"original").unwrap();
    image::RgbaImage::new(2, 2)
        .save(dir.path().join("first.png"))
        .unwrap();

    let stderr = failed_export(
        dir.path(),
        "2",
        r#"if [ "$FRAME_CAPTURE_FRAME" = 17 ]; then cp first.png "$FRAME_CAPTURE_PATH"; fi"#,
    );
    assert!(
        stderr.contains("host did not write a capture for frame 18"),
        "{stderr}"
    );
    assert_eq!(std::fs::read(output).unwrap(), b"original");
}
