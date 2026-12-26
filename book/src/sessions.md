# Read capture sessions

Read one environment-backed session during startup, then use its route in both
live and capture mode. The rendering functions below stand for the host
application's existing screenshot pipeline:

```rust,ignore
use frame_capture_routes::{CaptureEnv, CaptureRoute as _};

let session = CaptureEnv::frame_capture().read_session::<UiRoute>()?;
let route = *session.route();

if let Some(capture) = session.capture() {
    render(route, capture.size());
    wait_for_frame(capture.frame());
    save_png(capture.path())?;
} else {
    run_live(route);
}
```

`session.capture()` is `None` in live mode. In capture mode it contains the
validated PNG path, frame gate, and pixel size.

## Capture environment

`CaptureEnv::frame_capture()` reads these variables:

| Variable | Required | Default | Meaning |
| --- | --- | --- | --- |
| `FRAME_CAPTURE_ROUTE` | No | Catalog default | Route ID to render |
| `FRAME_CAPTURE_PATH` | For capture mode | None | PNG output file and capture-mode switch |
| `FRAME_CAPTURE_FRAME` | No | `12` | Positive, one-based frame gate |
| `FRAME_CAPTURE_WIDTH` | No | Route width | Capture width; pair with height |
| `FRAME_CAPTURE_HEIGHT` | No | Route height | Capture height; pair with width |
| `FRAME_CAPTURE_SCENARIO` | No | None | App-defined scenario ID |

Frame and size values only affect a capture when `FRAME_CAPTURE_PATH` is
present. The width and height overrides must be supplied together and both must
be greater than zero. The path must name a file with a stem and a lowercase
`.png` extension, such as `target/dashboard.png`.

Use `CaptureEnv::with_prefix("MY_APP")` for names such as
`MY_APP_CAPTURE_ROUTE` and `MY_APP_CAPTURE_PATH`. Use
`CaptureEnv::try_with_prefix` when the prefix comes from input and should return
an error instead of panicking.

## Read explicit inputs

In a test or launch tool, pass a slice of `CaptureLaunchEnvVar` values to
`CaptureEnv::reader`. The reader borrows the slice and uses only those values.
This session stays live even if the process has `FRAME_CAPTURE_PATH` set.

```rust,ignore
use frame_capture_routes::{CaptureEnv, CaptureLaunchEnvVar};

let env = CaptureEnv::frame_capture();
let vars = [CaptureLaunchEnvVar::new(env.route_var(), "desktop/review")];
let session = env.reader(&vars).read_session::<UiRoute>()?;
assert_eq!(*session.route(), UiRoute::Review);
assert!(!session.is_capture());
```

Explicit names match exactly, including case, on every platform. If a name
appears more than once, the last value wins. Calling `read_session` directly
on `CaptureEnv` uses the operating system's lookup rules, including
case-insensitive names on Windows.

## Read scenarios

Scenarios are typed application state IDs. A helper can return the typed
session and its error using only the route facade.

```rust,ignore
use frame_capture_routes::{CaptureEnv, CaptureEnvError, CaptureInputSession};

#[derive(
    frame_capture_routes::CaptureScenarioRoutes,
    Clone,
    Copy,
    Debug,
    Eq,
    PartialEq,
)]
enum UiScenario {
    Empty,
    Loaded,
    Alert,
}

fn read_session() -> Result<CaptureInputSession<UiRoute, UiScenario>, CaptureEnvError> {
    CaptureEnv::frame_capture().read_session_with_scenario()
}
```

Apply the selected scenario before rendering in either live or capture mode.
Scenario IDs describe application state and cannot contain path separators.
Route-only `read_session` does not consume `FRAME_CAPTURE_SCENARIO`; use
`read_session_with_scenario` or `read_session_with_inputs` when the application
supports scenarios. Bevy's plain `read_bevy_session` rejects a supplied
scenario to prevent silently ignoring it.

## Diagnose invalid sessions

| Symptom | Cause | Action |
| --- | --- | --- |
| Unknown capture route or scenario | The environment ID is not in the typed catalog | Use one of the expected IDs printed in the error |
| “set both … width and … height” | Only one size override is set | Set both variables or unset both |
| Output-path error | The path is empty or does not name a `.png` file | Provide a PNG filename such as `target/dashboard.png` |
| No capture is written | `FRAME_CAPTURE_PATH` is absent | Set the path variable to enable capture mode |
