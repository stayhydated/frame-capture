# Export a route as video

## Export a native FFrames timeline

From the repository root, `just example-fframes-video` renders the complete
Orbit route to `target/fframes/orbit.mp4` in one host process. The FFrames
CPU backend schedules frames, rasterizes each scene, encodes segments, and
muxes them with the video's audio timeline. The example has a silent timeline.

For a clip, pass FFrames a zero-based range with an exclusive end. This
exports the Transit animation from 1 to 2 seconds at its native 30 FPS.

```sh
FFMPEG_FORCE_BUILD=1 FRAME_CAPTURE_ROUTE=fframes/transit \
cargo run --locked --manifest-path examples/fframes/Cargo.toml --features native-video -- \
  render 30..60 -o target/transit.mp4
```

On Windows, configure the shared FFmpeg SDK using the [Windows setup instructions][windows].
Run the same clip from PowerShell.

```powershell
$env:FRAME_CAPTURE_ROUTE = 'fframes/transit'
cargo run --locked --manifest-path examples/fframes/Cargo.toml --features native-video -- render 30..60 -o target/transit.mp4
```

On Linux and macOS, the `native-video` build uses x264 development files.
The [encoder build notes][encoder] cover the native prerequisites.

## Export a clip from a PNG capture host

The `frame-capture-video` command works with hosts that save numbered stills.
Its default backend runs `ffmpeg` with `libx264` on `PATH`. On Windows,
Linux and macOS, build the exporter with `--features fframes` to feed the decoded RGBA
pixels to FFrames' linked encoder.

For a repeatable route, build the host once and pass its executable after `--`.
This example writes frames 31 through 60 of the Transit route at 30 FPS.

```sh
cargo build --manifest-path examples/fframes/Cargo.toml --locked
FRAME_CAPTURE_ROUTE=fframes/transit \
cargo run --locked -p frame-capture-video -- \
  --start-frame 31 --frames 30 --fps 30 --output target/transit.mp4 -- \
  examples/fframes/target/debug/frame-capture-example-fframes
```

The exporter launches the supplied command once per frame in the current working
directory. Use a host that can reproduce its state on each launch. The host
inherits the route, scenario, width, and height from the environment and
receives a temporary PNG path and the requested one-based frame number.
`--start-frame` defaults to 1 and `--fps` defaults to 30. FPS controls
playback speed. The host controls how its scene advances between frame numbers.

Each PNG must have the same dimensions as the first. The exporter preserves
those dimensions, including odd widths and heights. Even dimensions use
4:2:0 chroma sampling for broad player compatibility. Odd dimensions use
4:4:4. The video discards alpha.

Pass a file path ending in `.mp4` to `--output`. The exporter rejects an
existing directory at that path before launching the host. It creates missing
parent directories and installs the MP4 after the last frame encodes successfully.
A failed host or encoder leaves an existing destination intact.

## Record frames in one running application

For a stateful renderer, depend on `frame-capture-video` with
`default-features = false`. Open an `Mp4Encoder` with the output path,
`PixelSize`, and a positive frame rate. Call `write_rgba` once per rendered
frame with tightly packed RGBA8 bytes, then call `finish` and propagate its
result. This keeps window, renderer, and simulation state alive throughout
the recording. The [encoder example][encoder] shows the complete lifecycle.

[encoder]: https://github.com/stayhydated/frame-capture/blob/master/crates/frame-capture-video/README.md
[windows]: https://github.com/stayhydated/frame-capture/blob/master/crates/frame-capture-video/README.md#windows
