use std::{error::Error, fs, io, num::NonZeroU32, process::Command};

use frame_capture_video::{Mp4Encoder, PixelSize};

#[test]
fn invalid_output_and_unrepresentable_frame_size_fail_before_encoding() {
    let fps = NonZeroU32::new(24).unwrap();
    for (path, size) in [
        ("still.png", PixelSize::new(1, 1)),
        ("movie.mp4/.", PixelSize::new(1, 1)),
        // Exactly 2^63 bytes, representable as usize on 64-bit but too long for a slice.
        ("movie.mp4", PixelSize::new(1 << 31, 1 << 30)),
        ("movie.mp4", PixelSize::new(u32::MAX, u32::MAX)),
    ] {
        assert_eq!(
            Mp4Encoder::new(path, size, fps).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
}

#[test]
fn existing_directory_is_rejected_before_encoding() {
    let directory = tempfile::tempdir().unwrap();
    let output = directory.path().join("movie.mp4");
    fs::create_dir(&output).unwrap();
    let error =
        Mp4Encoder::new(&output, PixelSize::new(2, 2), NonZeroU32::new(24).unwrap()).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
#[ignore = "requires ffprobe and an available H.264 encoder"]
fn export_preserves_odd_dimensions_rate_and_frame_count() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("vidéos de test/movie.MP4");
    let mut encoder = Mp4Encoder::new(&path, PixelSize::new(7, 5), NonZeroU32::new(24).unwrap())?;
    for red in [0, 64, 128] {
        encoder.write_rgba(&[red, 0, 0, 255].repeat(7 * 5))?;
    }
    encoder.finish()?;
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-count_frames",
            "-show_entries",
            "stream=codec_name,width,height,r_frame_rate,nb_read_frames",
            "-of",
            "default=nw=1",
        ])
        .arg(path)
        .output()?;
    assert!(
        probe.status.success(),
        "{}",
        String::from_utf8_lossy(&probe.stderr)
    );
    let properties = String::from_utf8(probe.stdout)?;
    for expected in [
        "codec_name=h264",
        "width=7",
        "height=5",
        "r_frame_rate=24/1",
        "nb_read_frames=3",
    ] {
        assert!(
            properties.lines().any(|line| line == expected),
            "missing {expected} in {properties}"
        );
    }
    Ok(())
}

#[test]
#[cfg_attr(
    not(all(
        feature = "fframes",
        any(windows, target_os = "linux", target_os = "macos")
    )),
    ignore = "requires ffmpeg with libx264"
)]
fn abandoned_and_empty_exports_preserve_the_destination() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("existing.mp4");
    fs::write(&path, b"original")?;
    let start = || Mp4Encoder::new(&path, PixelSize::new(2, 2), NonZeroU32::new(30).unwrap());
    let mut encoder = start()?;
    assert_eq!(
        encoder.write_rgba(&[0; 15]).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    encoder.write_rgba(&[0; 16])?;
    drop(encoder);
    assert!(start()?.finish().is_err());
    assert_eq!(fs::read(path)?, b"original");
    assert_eq!(fs::read_dir(directory.path())?.count(), 1);
    Ok(())
}
