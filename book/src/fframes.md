# Capture an fframes video frame

Use `frame-capture-routes` to select an fframes video and render a still from
its timeline. The example uses the fframes 1.4.4 CPU renderer and builds with
its own lockfile. For the native FFmpeg dependencies, see the
[fframes build requirements][requirements].

## Capture a still

From the repository root, run this command to capture the Transit animation
at one second.

```sh
FRAME_CAPTURE_ROUTE=fframes/transit \
FRAME_CAPTURE_FRAME=31 \
FRAME_CAPTURE_WIDTH=960 \
FRAME_CAPTURE_HEIGHT=540 \
FRAME_CAPTURE_PATH=target/stills/transit.png \
cargo run --manifest-path examples/fframes/Cargo.toml --locked
```

Both `fframes/orbit` (the default) and `fframes/transit` run at 30 FPS for
120 frames. Capture frame 31 selects fframes index 30. The command creates
`target/stills` and saves a 960×540 PNG. Omitting the size overrides uses the
route's 480×270 default.

An explicit fframes subcommand uses the selected route and ignores inherited
PNG path, frame, and size settings. With no subcommand, the binary captures
a still when `FRAME_CAPTURE_PATH` is set and otherwise runs the default
fframes command. This command prints the Transit timeline.

```sh
FRAME_CAPTURE_ROUTE=fframes/transit \
cargo run --manifest-path examples/fframes/Cargo.toml --locked -- timeline
```

For an MP4, enable `native-video` and use the FFrames `render` command to
encode the selected timeline in one process. See [Export a route as video](video.md).
On Windows, point `FFMPEG_DIR` at the shared FFmpeg SDK and put its DLLs on
`PATH` before building or running the example.

## Connect your video

1. Define the routes with `CaptureRouteRoutes`. Parse the fframes CLI and use
   `env.read_route::<Route>()?` on a `CaptureEnv::frame_capture()` to select
   the video. Only when no subcommand was given, check for a still capture
   with `env.read_capture(route.spec().default_size())?`.
2. For a capture, create an fframes `Previewer` with the video's usual
   `RenderOptions`, including its media provider. Call `svg_tree` with
   `capture.frame().get() - 1` converted to `usize`. This resolves the scene
   at the requested frame and reports a frame outside the video as an error.
3. Pass the tree, the video's background color, and both dimensions from
   `capture.size()` to `CpuFrameRenderer::render_tree`. This scales the
   composition to fill the output. Use the video's aspect ratio to preserve
   its proportions.
4. Create the parent directory and call `save_png(capture.path())` on the
   rendered frame. For a live session, pass the same video to the host's
   usual CLI or previewer.

The [example entry point][entry] implements both paths.

[entry]: https://github.com/stayhydated/frame-capture/blob/master/examples/fframes/src/main.rs
[requirements]: https://github.com/dmtrKovalenko/fframes/tree/8309eb9c90d8fd38e21999422994394cc471cb1b#requirements
