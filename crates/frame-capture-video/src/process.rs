use std::{
    io::{self, Write as _},
    num::NonZeroU32,
    path::Path,
    process::{Child, Command, Stdio},
};

use frame_capture::PixelSize;

pub(super) struct Encoder {
    child: Child,
}

impl Encoder {
    pub(super) fn new(path: &Path, size: PixelSize, fps: NonZeroU32) -> io::Result<Self> {
        let format = if size.width().is_multiple_of(2) && size.height().is_multiple_of(2) {
            "yuv420p"
        } else {
            "yuv444p"
        };
        let child = Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"])
            .args(["-f", "rawvideo", "-pixel_format", "rgba"])
            .args([
                "-video_size",
                &size.to_string(),
                "-framerate",
                &fps.to_string(),
            ])
            .args(["-i", "pipe:0", "-an", "-c:v", "libx264", "-pix_fmt", format])
            .args(["-movflags", "+faststart", "-f", "mp4"])
            .arg(path)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| io::Error::new(e.kind(), format!("could not start ffmpeg: {e}")))?;
        Ok(Self { child })
    }

    pub(super) fn write_rgba(&mut self, pixels: &[u8]) -> io::Result<()> {
        self.child
            .stdin
            .as_mut()
            .expect("input is open until finish")
            .write_all(pixels)
    }

    pub(super) fn finish(mut self, _path: &Path) -> io::Result<()> {
        self.child.stdin.take();
        let status = self.child.wait()?;
        if !status.success() {
            return Err(io::Error::other(format!("ffmpeg exited with {status}")));
        }
        Ok(())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // Reap the encoder even when the renderer fails in the middle of a frame.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
