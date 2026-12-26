# frame-capture-video

Export a numbered range of route captures as a silent H.264 MP4, or stream
RGBA8 frames directly from a running Rust renderer. Requires Rust 1.101 or newer.
The default encoder runs an `ffmpeg` executable with
`libx264` on `PATH`. On Windows, Linux and macOS, enable the `fframes` Cargo feature
to encode in-process with FFrames' RGBA converter, H.264 encoder and MP4 muxer.
Both backends support the same CLI and `Mp4Encoder` API.

## Export a route

Pass a capture-enabled executable and its arguments after `--`. This example
requests frames 1 through 120 and plays them back at 30 frames per second.

```sh
FRAME_CAPTURE_ROUTE=fframes/orbit \
frame-capture-video --output orbit.mp4 --frames 120 --fps 30 -- ./my-video
```

Pass an MP4 file path to `--output`. The command rejects an existing directory
before launching the host, even if the directory name ends in `.mp4`.

The command launches the host once per frame. It sets `FRAME_CAPTURE_PATH` to
a temporary PNG and `FRAME_CAPTURE_FRAME` to the one-based frame number. The
host inherits the route, scenario, and size settings. Use `--start-frame` to
select a later starting frame. The MP4 appears after the encoder finishes.

## Encode inside a renderer

For continuous animation, create one `Mp4Encoder`, send it tightly packed RGBA8
pixels in presentation order, and finish the export.

```rust
use std::num::NonZeroU32;

use frame_capture_video::{Mp4Encoder, PixelSize};

fn export() -> std::io::Result<()> {
    let size = PixelSize::new(64, 64);
    let mut movie = Mp4Encoder::new("captures/fade.mp4", size, NonZeroU32::new(30).unwrap())?;
    for red in 0..=255 {
        movie.write_rgba(&[red, 0, 0, 255].repeat(64 * 64))?;
    }
    movie.finish()
}
```

The default `cli` feature builds the command. Set `default-features = false`
when depending on the encoder library alone.

## Build with the linked encoder

Enable `features = ["fframes"]` on the library dependency or add
`--features fframes` when building the CLI. Choose a UTF-8 output directory.
For a host that implements `fframes::Video`, the FFrames `render` command
exports the whole timeline or a clip in one launch.

### Windows

For x64 Windows, install the MSVC Rust toolchain, Visual Studio C++ build tools
and LLVM. Extract the [FFmpeg 9.0.2 full shared build][windows-sdk], which includes
libx264, the C headers, import libraries and DLLs. Set these variables in
PowerShell, adjusting the paths to your installations.

```powershell
$env:FFMPEG_DIR = 'C:\tools\ffmpeg-9.0.2-full_build-shared'
$env:LIBCLANG_PATH = "$env:ProgramFiles\LLVM\bin"
$env:Path = "$env:FFMPEG_DIR\bin;$env:Path"
cargo build --locked -p frame-capture-video --features fframes
```

At runtime, put the SDK's DLLs beside the application or keep its `bin`
directory on `PATH`. The linked backend calls the DLLs directly. For the
default executable backend, put an `ffmpeg.exe` with libx264 on `PATH`.

### Linux and macOS

The feature enables FFrames'
`h264` and `libav-agree-gpl` features. Install x264 development files,
pkg-config, Clang and NASM for the native build. If a prebuilt FFmpeg archive
links against a different x264 version, clean the package with
`cargo clean -p ffmpeg-sys-fframes` and rebuild with `FFMPEG_FORCE_BUILD=1`.
For the standalone example, pass `--manifest-path examples/fframes/Cargo.toml`
to the clean command.

[windows-sdk]: https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2
