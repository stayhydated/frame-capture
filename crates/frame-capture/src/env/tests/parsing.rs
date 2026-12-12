use std::{assert_matches, num::NonZeroU32};

use super::{super::*, support::*};

#[test]
fn capture_frames_cover_nonzero_parse_display_and_serde_contracts() {
    let nonzero = NonZeroU32::new(3).unwrap();
    let frame = CaptureFrame::from_nonzero(nonzero);
    assert_eq!(frame.get(), 3);
    assert_eq!(frame.into_nonzero(), nonzero);
    assert_eq!(CaptureFrame::from(nonzero), frame);
    assert_eq!(NonZeroU32::from(frame), nonzero);
    assert_eq!(frame.to_string(), "3");
    assert_eq!("3".parse::<CaptureFrame>().unwrap(), frame);
    assert_matches!(
        "three".parse::<CaptureFrame>(),
        Err(ParseCaptureFrameError::Invalid { .. })
    );
    assert_eq!(
        "0".parse::<CaptureFrame>(),
        Err(ParseCaptureFrameError::Zero)
    );
    assert_eq!(serde_json::to_string(&frame).unwrap(), "3");
    assert!(serde_json::from_str::<CaptureFrame>("0").is_err());
    assert!(std::panic::catch_unwind(|| CaptureFrame::new(0)).is_err());
}

#[test]
fn capture_frame_parser_preserves_integer_error_categories() {
    for value in ["1", "+1", "4294967295"] {
        assert_eq!(
            value.parse::<CaptureFrame>().unwrap().get(),
            value.parse::<u32>().unwrap(),
        );
    }
    for value in ["0", "+0", "000"] {
        assert_eq!(
            value.parse::<CaptureFrame>(),
            Err(ParseCaptureFrameError::Zero)
        );
    }
    for value in ["", "-1", " 1", "1 ", "4294967296"] {
        assert_matches!(
            value.parse::<CaptureFrame>(),
            Err(ParseCaptureFrameError::Invalid { value: actual }) if actual == value,
        );
    }
}

#[test]
fn capture_env_builder_sets_every_protocol_name() {
    let env = CaptureEnv::builder()
        .route_var("APP_ROUTE")
        .unwrap()
        .path_var("APP_PATH")
        .unwrap()
        .frame_var("APP_FRAME")
        .unwrap()
        .width_var("APP_WIDTH")
        .unwrap()
        .height_var("APP_HEIGHT")
        .unwrap()
        .scenario_var("APP_SCENARIO")
        .unwrap()
        .build();
    assert_eq!(
        [
            env.route_var(),
            env.path_var(),
            env.frame_var(),
            env.width_var(),
            env.height_var(),
            env.scenario_var()
        ],
        [
            "APP_ROUTE",
            "APP_PATH",
            "APP_FRAME",
            "APP_WIDTH",
            "APP_HEIGHT",
            "APP_SCENARIO"
        ]
    );
    assert_eq!(
        CaptureEnv::with_prefix("APP2").route_var(),
        "APP2_CAPTURE_ROUTE"
    );
    assert_eq!(CaptureEnv::default(), CaptureEnv::frame_capture());
    assert!(std::panic::catch_unwind(|| CaptureEnv::with_prefix("BAD=APP")).is_err());
}

#[test]
fn capture_env_reads_route_and_scenario_values_and_errors() {
    let env = env("FRAME_CAPTURE_ENV_IDS_TEST");
    assert_eq!(Route::Root.spec().id(), "root");
    assert_eq!(Scenario::Loaded.id(), "loaded");
    let default = CaptureRouteId::new("root").unwrap();
    let defaults = env.reader(&[]);
    assert_eq!(defaults.read_route::<Route>().unwrap(), Route::Root);
    assert_eq!(defaults.read_scenario::<Scenario>().unwrap(), None);
    assert_eq!(defaults.read_scenario_id().unwrap(), None);

    let selected = [
        var(env.route_var(), "review"),
        var(env.scenario_var(), "loaded"),
    ];
    let reader = env.reader(&selected);
    assert_eq!(reader.read_route::<Route>().unwrap(), Route::Review);
    assert_eq!(
        reader.read_route_id_or(&default).unwrap(),
        (
            CaptureRouteId::new("review").unwrap(),
            CaptureRouteSource::Env
        )
    );
    assert_eq!(
        reader.read_scenario::<Scenario>().unwrap(),
        Some(Scenario::Loaded)
    );
    assert_eq!(
        reader.read_scenario_id().unwrap().unwrap().as_str(),
        "loaded"
    );

    let unknown = [
        var(env.route_var(), "missing"),
        var(env.scenario_var(), "missing"),
    ];
    let reader = env.reader(&unknown);
    assert_matches!(
        reader.read_route::<Route>(),
        Err(CaptureEnvError::InvalidRoute { .. })
    );
    assert_matches!(
        reader.read_scenario::<Scenario>(),
        Err(CaptureEnvError::InvalidScenario { .. })
    );

    let invalid = [
        var(env.route_var(), "../missing"),
        var(env.scenario_var(), "states/loaded"),
    ];
    let reader = env.reader(&invalid);
    assert_matches!(
        reader.read_route_id_or(&default),
        Err(CaptureEnvError::InvalidRouteId { .. })
    );
    assert_matches!(
        reader.read_scenario_id(),
        Err(CaptureEnvError::InvalidStateId { .. })
    );
}

#[cfg(any(unix, windows))]
#[test]
fn capture_env_rejects_non_unicode_string_values() {
    let env = env("FRAME_CAPTURE_ENV_UNICODE_TEST");
    let vars = [var(env.route_var(), non_unicode())];
    assert_eq!(
        env.reader(&vars).read_route::<Route>(),
        Err(CaptureEnvError::NotUnicode {
            var: env.route_var().to_owned()
        })
    );
}

#[test]
fn explicit_inputs_use_the_last_exact_match() {
    let env = CaptureEnv::frame_capture();
    let vars = [
        var(env.route_var(), "invalid"),
        var(env.route_var(), "review"),
        var("frame_capture_route", "root"),
        var("frame_capture_path", "ignored.png"),
    ];
    let reader = env.reader(&vars);
    assert_eq!(reader.read_route::<Route>(), Ok(Route::Review));
    assert!(!reader.is_capture_requested());
}
