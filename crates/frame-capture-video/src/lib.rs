//! Stream consecutive RGBA frames to a silent H.264 MP4 using FFmpeg. On Windows,
//! Linux and macOS, the `fframes` feature links the FFrames encoder into the application.
//!
//! ```no_run
//! use std::num::NonZeroU32;
//! use frame_capture_video::{Mp4Encoder, PixelSize};
//!
//! let mut video = Mp4Encoder::new("captures/colors.mp4", PixelSize::new(1, 1), NonZeroU32::new(30).unwrap())?;
//! for red in 0..=255 {
//!     video.write_rgba(&[red, 0, 0, 255])?;
//! }
//! video.finish()?;
//! # Ok::<(), std::io::Error>(())
//! ```

use std::{
    fmt, fs, io,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

pub use frame_capture::PixelSize;
use tempfile::TempPath;

#[cfg_attr(
    all(
        feature = "fframes",
        any(windows, target_os = "linux", target_os = "macos")
    ),
    path = "native.rs"
)]
#[cfg_attr(
    not(all(
        feature = "fframes",
        any(windows, target_os = "linux", target_os = "macos")
    )),
    path = "process.rs"
)]
mod backend;

/// A streaming MP4 export. Call [`Self::finish`] to publish the completed movie.
/// Dropping the encoder discards the partial export.
pub struct Mp4Encoder {
    backend: Option<backend::Encoder>,
    temporary: TempPath,
    destination: PathBuf,
    bytes_per_frame: usize,
    has_frames: bool,
}

impl fmt::Debug for Mp4Encoder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mp4Encoder")
            .field("destination", &self.destination)
            .finish_non_exhaustive()
    }
}

impl Mp4Encoder {
    /// Starts an H.264 export at the given size and playback rate.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid output settings, an inaccessible output
    /// directory, or failure to initialize the encoder.
    pub fn new(path: impl AsRef<Path>, size: PixelSize, fps: NonZeroU32) -> io::Result<Self> {
        let path = path.as_ref();
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mp4"))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "video output must end in .mp4",
            ));
        }
        let bytes_per_frame = u64::from(size.width())
            .checked_mul(u64::from(size.height()) * 4)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "RGBA frame is too large")
            })?;
        let destination = std::path::absolute(path)?;
        let parent = destination.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "video output needs a parent directory",
            )
        })?;
        fs::create_dir_all(parent)?;
        let temporary = tempfile::Builder::new()
            .suffix(".mp4")
            .tempfile_in(parent)?
            .into_temp_path();
        let backend = backend::Encoder::new(&temporary, size, fps)?;
        Ok(Self {
            backend: Some(backend),
            temporary,
            destination,
            bytes_per_frame,
            has_frames: false,
        })
    }

    /// Appends one tightly packed, row-major RGBA8 frame. MP4 discards alpha.
    ///
    /// # Errors
    ///
    /// Returns an error for an incorrect frame length or an interrupted encoder.
    pub fn write_rgba(&mut self, pixels: &[u8]) -> io::Result<()> {
        if pixels.len() != self.bytes_per_frame {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "expected {} RGBA bytes, received {}",
                    self.bytes_per_frame,
                    pixels.len()
                ),
            ));
        }
        let backend = self
            .backend
            .as_mut()
            .ok_or_else(|| io::Error::other("encoder has failed"))?;
        if let Err(error) = backend.write_rgba(pixels) {
            self.backend.take();
            return Err(error);
        }
        self.has_frames = true;
        Ok(())
    }

    /// Flushes the encoder and atomically replaces the destination after success.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty video, a failed encode, or an output file
    /// that could not be installed.
    pub fn finish(mut self) -> io::Result<()> {
        if !self.has_frames {
            return Err(io::Error::other("cannot finish an empty video"));
        }
        let backend = self
            .backend
            .take()
            .ok_or_else(|| io::Error::other("encoder has failed"))?;
        backend.finish(&self.temporary)?;
        self.temporary
            .persist(&self.destination)
            .map_err(|e| e.error)
    }
}
