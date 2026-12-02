use std::{error::Error, fs, process::ExitCode};

use fframes::{CpuFrameRenderer, FrameRenderer as _, Previewer, RenderOptions, Video};
use frame_capture_routes::{CaptureConfig, CaptureEnv};

mod video;
use video::MotionStudy;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let session = CaptureEnv::frame_capture().read_session::<MotionStudy>()?;
    let video = session.route();
    let options = RenderOptions::default();

    if let Some(capture) = session.capture() {
        save_frame(video, &options, capture)?;
        println!("Screenshot saved to {}", capture.path().display());
        return Ok(ExitCode::SUCCESS);
    }

    let args = fframes::cli::parse::<fframes::cli::NoArgs>();
    if matches!(args.command, None | Some(fframes::cli::Command::Render(_))) {
        let scratch = tempfile::tempdir()?;
        let segments = scratch.path().to_owned();
        let options = RenderOptions {
            tmp_files_directory: Some(&segments),
            ..options
        };
        return Ok(fframes::cli::new(video, options).args(args).run());
    }
    Ok(fframes::cli::new(video, options).args(args).run())
}

fn save_frame<V: Video>(
    video: &V,
    options: &RenderOptions<'_, '_>,
    capture: &CaptureConfig,
) -> Result<(), Box<dyn Error>> {
    let mut previewer = Previewer::new(video, options)?;
    // Capture frames start at one. The fframes timeline starts at zero.
    let index = usize::try_from(capture.frame().get() - 1)?;
    let tree = previewer.svg_tree(index)?;
    let (width, height) = capture.size().dimensions();
    let frame =
        CpuFrameRenderer::default().render_tree(&tree, V::BACKGROUND_COLOR, width, height)?;

    if let Some(parent) = capture.path().parent() {
        fs::create_dir_all(parent)?;
    }
    frame.save_png(capture.path())?;
    Ok(())
}
