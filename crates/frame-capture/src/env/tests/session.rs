use std::assert_matches;

use super::{super::*, support::*};
use crate::test_env::{NO_INPUTS, check};

#[test]
fn capture_env_reads_capture_defaults_overrides_and_errors() {
    let env = env("FRAME_CAPTURE_ENV_CONFIG_TEST");
    let default_size = PixelSize::new(640, 480);
    let read = || env.read_capture(default_size);
    let path = (env.path_var(), "capture.png");
    let width = (env.width_var(), "320");

    check(&env, "live", NO_INPUTS, || {
        assert!(!env.is_capture_requested());
        assert_eq!(read().unwrap(), None);
    });
    check(&env, "defaults", &[path], || {
        assert!(env.is_capture_requested());
        let capture = read().unwrap().unwrap();
        assert_eq!(capture.frame(), DEFAULT_CAPTURE_FRAME);
        assert_eq!(capture.size(), default_size);
    });
    check(&env, "bad frame", &[path, (env.frame_var(), "bad")], || {
        assert_matches!(read(), Err(CaptureEnvError::InvalidInteger { .. }));
    });
    check(&env, "zero frame", &[path, (env.frame_var(), "0")], || {
        assert_matches!(read(), Err(CaptureEnvError::ZeroDimension { .. }));
    });
    check(&env, "partial size", &[path, width], || {
        assert_matches!(read(), Err(CaptureEnvError::PartialSize { .. }));
    });
    check(
        &env,
        "bad height",
        &[path, width, (env.height_var(), "bad")],
        || {
            assert_matches!(read(), Err(CaptureEnvError::InvalidInteger { .. }));
        },
    );
    check(
        &env,
        "zero height",
        &[path, width, (env.height_var(), "0")],
        || {
            assert_matches!(read(), Err(CaptureEnvError::ZeroDimension { .. }));
        },
    );
    check(
        &env,
        "size override",
        &[path, width, (env.height_var(), "240")],
        || {
            assert_eq!(read().unwrap().unwrap().size(), PixelSize::new(320, 240));
        },
    );
    check(&env, "bad path", &[(env.path_var(), "capture.jpg")], || {
        assert_matches!(read(), Err(CaptureEnvError::InvalidOutputPath { .. }));
    });
}

#[test]
fn capture_env_session_alias_carries_typed_inputs() {
    let env = env("FRAME_CAPTURE_ENV_SESSION_ALIAS_TEST");
    check(
        &env,
        "live session",
        &[(env.route_var(), "review"), (env.scenario_var(), "loaded")],
        || {
            let session = env.read_session_with_scenario::<Route, Scenario>().unwrap();
            assert_eq!(session.route(), Route::Review);
            assert_eq!(session.scenario(), Some(Scenario::Loaded));
            assert!(!session.is_capture());
        },
    );
}
