# frame-capture

[![Codecov: frame-capture][codecov-badge]][codecov]
[![crates.io: frame-capture][crate-badge]][crate]

Target-neutral route and capture-session primitives for Rust applications.
Use this crate directly when building a custom renderer facade, launch tool, or
shared protocol layer. Bevy applications normally use
[`frame-capture-bevy`][bevy]; applications with an existing screenshot pipeline
normally use [`frame-capture-routes`][routes].

Requires Rust 1.100 or newer.

## Overview

The runtime surface provides typed route and scenario IDs,
`CaptureEnv`, capture sessions, pixel sizes, frame gates, launch environment
data, and validated PNG output paths.

Set `FRAME_CAPTURE_PATH` to a filename with a `.png` extension, such as
`captures/settings.png`, to select capture mode. A custom facade renders the
selected route at the requested size and frame and saves the PNG to that path.

## Features

The default feature set enables `macros`. `json-schema` is opt-in.

| Feature | Default | Purpose |
| --- | --- | --- |
| `json-schema` | No | Enables Schemars schemas for capture metadata and validated protocol values. |
| `macros` | Yes | Reexports `CaptureRoute` and `CaptureScenario` from `frame-capture-macros`. |

## Example

A launch tool can check a request before starting a child process.
`CaptureEnv::reader` borrows the supplied variables and ignores the process
environment, so omitted dimensions use the size passed to `read_capture`.

```rust
use frame_capture::{CaptureLaunchEnv, PixelSize};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let launch = CaptureLaunchEnv::builder()
        .route_id("settings")?
        .output_path("captures/settings.png")?
        .frame(2)?
        .build();

    let vars = launch.vars();
    let reader = launch.env().reader(&vars);
    let default_size = PixelSize::new(800, 600);
    let capture = reader.read_capture(default_size)?.expect("path supplied");
    assert_eq!(capture.size(), default_size);
    assert_eq!(capture.frame().get(), 2);
    Ok(())
}
```

[codecov-badge]: https://codecov.io/gh/stayhydated/frame-capture/branch/master/graph/badge.svg?component=frame-capture
[codecov]: https://codecov.io/gh/stayhydated/frame-capture
[crate-badge]: https://img.shields.io/crates/v/frame-capture.svg?label=frame-capture
[crate]: https://crates.io/crates/frame-capture
[bevy]: https://github.com/stayhydated/frame-capture/blob/master/crates/frame-capture-bevy/README.md
[routes]: https://github.com/stayhydated/frame-capture/blob/master/crates/frame-capture-routes/README.md
