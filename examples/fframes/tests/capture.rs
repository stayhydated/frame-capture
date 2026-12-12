use std::{error::Error, process::Command};

fn transit() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_frame-capture-example-fframes"));
    command
        .env("FRAME_CAPTURE_ROUTE", "fframes/transit")
        .env_remove("FRAME_CAPTURE_PATH")
        .env_remove("FRAME_CAPTURE_WIDTH")
        .env_remove("FRAME_CAPTURE_HEIGHT")
        .env_remove("FRAME_CAPTURE_FRAME");
    command
}

#[test]
fn first_capture_matches_the_first_fframes_frame() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let reference = dir.path().join("reference");
    let inherited = dir.path().join("inherited.png");
    let cli = transit()
        .env("FRAME_CAPTURE_PATH", &inherited)
        .env("FRAME_CAPTURE_WIDTH", "invalid")
        .args(["frame", "0", "-o"])
        .arg(&reference)
        .output()?;
    assert!(
        cli.status.success(),
        "{}",
        String::from_utf8_lossy(&cli.stderr)
    );
    assert!(!inherited.exists());

    let path = dir.path().join("nested/transit.png");
    let capture = transit()
        .env("FRAME_CAPTURE_PATH", &path)
        .env("FRAME_CAPTURE_FRAME", "1")
        .output()?;
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );
    assert_eq!(
        image::open(path)?.into_rgba8(),
        image::open(reference.join("0.png"))?.into_rgba8()
    );
    Ok(())
}

#[cfg(feature = "native-video")]
#[test]
fn explicit_render_ignores_an_inherited_capture_path() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let inherited = dir.path().join("inherited.png");
    let clip = dir.path().join("clip.mp4");
    let render = transit()
        .env("FRAME_CAPTURE_PATH", &inherited)
        .args(["render", "30..32", "-o"])
        .arg(&clip)
        .output()?;
    assert!(
        render.status.success(),
        "{}",
        String::from_utf8_lossy(&render.stderr)
    );
    assert!(!inherited.exists());
    assert!(clip.metadata()?.len() > 0);
    Ok(())
}

#[test]
fn final_frame_renders_at_the_requested_size_and_the_next_frame_fails() -> Result<(), Box<dyn Error>>
{
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("final.png");
    let capture = transit()
        .env("FRAME_CAPTURE_PATH", &path)
        .env("FRAME_CAPTURE_FRAME", "120")
        .env("FRAME_CAPTURE_WIDTH", "241")
        .env("FRAME_CAPTURE_HEIGHT", "111")
        .output()?;
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );
    assert_eq!(image::image_dimensions(path)?, (241, 111));

    let outside = dir.path().join("outside.png");
    let result = transit()
        .env("FRAME_CAPTURE_PATH", &outside)
        .env("FRAME_CAPTURE_FRAME", "121")
        .output()?;
    assert!(!result.status.success());
    assert!(!outside.exists());
    Ok(())
}
