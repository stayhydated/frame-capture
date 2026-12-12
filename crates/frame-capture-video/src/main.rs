//! Export a range of frames from a capture-enabled application.

use std::{
    ffi::OsString,
    fs,
    io::{BufReader, ErrorKind},
    num::NonZeroU32,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result, bail, ensure};
use clap::Parser;
use frame_capture::{CaptureEnv, CaptureFrame, PixelSize};
use frame_capture_video::Mp4Encoder;

mod output;

#[derive(Debug, Parser)]
#[command(
    version,
    about = "Export consecutive frames from a capture-enabled application to an H.264 MP4."
)]
struct Args {
    /// Destination .mp4 file.
    #[arg(short, long)]
    output: PathBuf,

    /// First one-based frame to request from the host.
    #[arg(long, default_value = "1")]
    start_frame: CaptureFrame,

    /// Number of consecutive frames to export.
    #[arg(long)]
    frames: NonZeroU32,

    /// Playback frames per second.
    #[arg(long, default_value = "30")]
    fps: NonZeroU32,

    /// Capture-enabled executable and its arguments, following --.
    #[arg(last = true, required = true, num_args = 1..)]
    command: Vec<OsString>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    output::validate_output(&args.output)?;
    let start = args.start_frame.get();
    let end = start
        .checked_add(args.frames.get() - 1)
        .context("frame range exceeds the largest capture frame")?;
    let directory = tempfile::tempdir().context("creating temporary capture directory")?;
    let path = directory.path().join("frame.png");
    let env = CaptureEnv::frame_capture();
    let mut command = Command::new(&args.command[0]);
    command.args(&args.command[1..]).env(env.path_var(), &path);

    let first = capture_frame(&mut command, &env, &path, start)?;
    let size = PixelSize::new(first.width(), first.height());
    let mut encoder = Mp4Encoder::new(&args.output, size, args.fps)?;
    encoder.write_rgba(&first)?;
    drop(first);
    for frame in (start..=end).skip(1) {
        let pixels = capture_frame(&mut command, &env, &path, frame)?;
        ensure!(
            pixels.dimensions() == size.dimensions(),
            "frame {frame} is {}x{}, expected {size}",
            pixels.width(),
            pixels.height()
        );
        encoder
            .write_rgba(&pixels)
            .with_context(|| format!("writing frame {frame}"))?;
    }
    encoder
        .finish()
        .with_context(|| format!("finishing {}", args.output.display()))?;
    println!("Video saved to {}", args.output.display());
    Ok(())
}

fn capture_frame(
    command: &mut Command,
    env: &CaptureEnv,
    path: &Path,
    frame: u32,
) -> Result<image::RgbaImage> {
    let status = command
        .env(env.frame_var(), frame.to_string())
        .status()
        .with_context(|| format!("starting {:?} for frame {frame}", command.get_program()))?;
    ensure!(
        status.success(),
        "host failed on frame {frame} with {status}"
    );
    let file = match fs::File::open(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            bail!(
                "host did not write a capture for frame {frame} to {}",
                env.path_var()
            );
        },
        result => result.with_context(|| format!("opening capture for frame {frame}"))?,
    };
    // The temporary name always ends in .png. Only the host's bytes can
    // identify the actual format.
    let pixels = image::ImageReader::new(BufReader::new(file))
        .with_guessed_format()
        .with_context(|| format!("reading capture for frame {frame}"))?;
    ensure!(
        pixels.format() == Some(image::ImageFormat::Png),
        "host did not produce a PNG for frame {frame}"
    );
    let pixels = pixels
        .decode()
        .with_context(|| format!("decoding frame {frame}"))?
        .into_rgba8();
    // A host that exits successfully without writing its PNG must fail the next capture.
    fs::remove_file(path)?;
    Ok(pixels)
}
