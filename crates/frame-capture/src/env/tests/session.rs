use std::assert_matches;

use super::{super::*, support::*};

#[test]
fn capture_env_reads_capture_defaults_overrides_and_errors() {
    let env = env("FRAME_CAPTURE_ENV_CONFIG_TEST");
    let default_size = PixelSize::new(640, 480);
    let read = |vars: &[CaptureLaunchEnvVar]| env.reader(vars).read_capture(default_size);
    let path = || var(env.path_var(), "capture.png");
    let width = || var(env.width_var(), "320");

    assert!(!env.reader(&[]).is_capture_requested());
    assert_eq!(read(&[]).unwrap(), None);
    assert!(env.reader(&[path()]).is_capture_requested());
    let capture = read(&[path()]).unwrap().unwrap();
    assert_eq!(capture.frame(), DEFAULT_CAPTURE_FRAME);
    assert_eq!(capture.size(), default_size);

    assert_matches!(
        read(&[path(), var(env.frame_var(), "bad")]),
        Err(CaptureEnvError::InvalidInteger { .. })
    );
    assert_matches!(
        read(&[path(), var(env.frame_var(), "0")]),
        Err(CaptureEnvError::ZeroDimension { .. })
    );
    assert_matches!(
        read(&[path(), width()]),
        Err(CaptureEnvError::PartialSize { .. })
    );
    assert_matches!(
        read(&[path(), width(), var(env.height_var(), "bad")]),
        Err(CaptureEnvError::InvalidInteger { .. })
    );
    assert_matches!(
        read(&[path(), width(), var(env.height_var(), "0")]),
        Err(CaptureEnvError::ZeroDimension { .. })
    );
    let overrides = [path(), width(), var(env.height_var(), "240")];
    assert_eq!(
        read(&overrides).unwrap().unwrap().size(),
        PixelSize::new(320, 240)
    );
    assert_matches!(
        read(&[var(env.path_var(), "capture.jpg")]),
        Err(CaptureEnvError::InvalidOutputPath { .. })
    );
    assert_matches!(
        read(&[var(env.path_var(), "captures/.png")]),
        Err(CaptureEnvError::InvalidOutputPath {
            source: CaptureOutputPathError::MissingExtension,
            ..
        })
    );
}

#[test]
fn capture_env_session_alias_carries_typed_inputs() {
    let env = env("FRAME_CAPTURE_ENV_SESSION_ALIAS_TEST");
    let vars = [
        var(env.route_var(), "review"),
        var(env.scenario_var(), "loaded"),
    ];
    let session = env
        .reader(&vars)
        .read_session_with_scenario::<Route, Scenario>()
        .unwrap();
    assert_eq!(session.route(), Route::Review);
    assert_eq!(session.scenario(), Some(Scenario::Loaded));
    assert!(!session.is_capture());
}

#[test]
fn omitted_path_skips_capture_errors_and_present_path_preserves_error_order() {
    let env = CaptureEnv::frame_capture();
    let inputs = [
        var(env.path_var(), ""),
        var(env.frame_var(), "4294967296"),
        var(env.width_var(), "0"),
        var(env.scenario_var(), "unknown"),
    ];
    let live = env.reader(&inputs[1..]);
    assert!(!live.read_session::<Route>().unwrap().is_capture());
    assert_matches!(
        live.read_session_with_inputs::<Route, Scenario>(),
        Err(CaptureEnvError::InvalidScenario { .. })
    );
    let requested = env.reader(&inputs);
    assert!(requested.is_capture_requested());
    assert_eq!(
        requested.read_session_with_inputs::<Route, Scenario>(),
        Err(CaptureEnvError::InvalidInteger {
            var: env.frame_var().to_owned(),
            value: "4294967296".to_owned(),
        })
    );
}
