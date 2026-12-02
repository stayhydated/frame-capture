use fframes::{AudioMap, Duration, FFramesContext, Frame, Svgr, Video, svgr};
use frame_capture_routes::CaptureRouteRoutes;
use std::f64::consts::TAU;

#[derive(CaptureRouteRoutes, Clone, Copy, Debug, Eq, PartialEq)]
#[capture_route(default = Orbit, size = "480x270")]
pub(super) enum MotionStudy {
    #[capture_route(id = "fframes/orbit", title = "Orbit")]
    Orbit,
    #[capture_route(id = "fframes/transit", title = "Transit")]
    Transit,
}

impl Video for MotionStudy {
    const FPS: usize = 30;
    const WIDTH: usize = 480;
    const HEIGHT: usize = 270;

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(120)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame(&self, frame: Frame, _ctx: &FFramesContext<'_, '_>) -> Svgr<'_> {
        let phase = frame.index as f64 / 120.0 * TAU;
        match self {
            Self::Orbit => {
                let x = 240.0 + 160.0 * phase.cos();
                let y = 135.0 + 84.0 * phase.sin();
                svgr!(
                    <svg xmlns="http://www.w3.org/2000/svg" width="480" height="270">
                        <rect width="480" height="270" fill="#112b35"/>
                        <ellipse cx="240" cy="135" rx="160" ry="84" fill="none" stroke="#58928c"/>
                        <circle cx="240" cy="135" r="33" fill="#f7ba76"/>
                        <circle cx={x} cy={y} r="13" fill="#b8e6d2"/>
                    </svg>
                )
            },
            Self::Transit => {
                let x = 240.0 - 125.0 * phase.cos();
                svgr!(
                    <svg xmlns="http://www.w3.org/2000/svg" width="480" height="270">
                        <rect width="480" height="270" fill="#302744"/>
                        <circle cx="240" cy="135" r="99" fill="none" stroke="#745165"/>
                        <circle cx="240" cy="135" r="88" fill="#f6a46a"/>
                        <circle cx={x} cy="127" r="43" fill="#4c3856"/>
                    </svg>
                )
            },
        }
    }
}
