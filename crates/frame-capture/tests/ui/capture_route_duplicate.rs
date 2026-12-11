#[derive(frame_capture_macros::CaptureRoute, Clone, Copy, Eq, PartialEq)]
#[capture_route(id_prefix = "desktop", size = "320x180")]
enum Route {
    ToolSettings,
    #[capture_route(id = "tool_settings")]
    Preferences,
}

fn main() {}
