use super::{super::*, support::*};
use crate::test_env::check;

fn compare(env: &CaptureEnv, vars: &[CaptureLaunchEnvVar]) {
    let reader = env.reader(vars);
    let default = CaptureRouteId::new("root").unwrap();
    let size = PixelSize::new(640, 480);

    assert_eq!(reader.is_capture_requested(), env.is_capture_requested());
    assert_eq!(reader.read_route::<Route>(), env.read_route::<Route>());
    assert_eq!(
        reader.read_route_id_or(&default),
        env.read_route_id_or(&default)
    );
    assert_eq!(
        reader.read_scenario::<Scenario>(),
        env.read_scenario::<Scenario>()
    );
    assert_eq!(reader.read_scenario_id(), env.read_scenario_id());
    assert_eq!(reader.read_capture(size), env.read_capture(size));
    assert_eq!(reader.read_session::<Route>(), env.read_session::<Route>());
    assert_eq!(
        reader.read_session_with_inputs::<Route, Scenario>(),
        env.read_session_with_inputs::<Route, Scenario>()
    );
    assert_eq!(
        reader.read_session_with_scenario::<Route, Scenario>(),
        env.read_session_with_scenario::<Route, Scenario>()
    );
}

#[test]
fn process_and_explicit_inputs_agree_on_all_omissions() {
    let set = env("FRAME_CAPTURE_PARITY_SET");
    let missing = env("FRAME_CAPTURE_PARITY_MISSING");

    for (case, [route, path, frame, width, height, scenario]) in [
        (
            "normal",
            ["review", "capture.png", "7", "320", "240", "loaded"],
        ),
        (
            "unusual",
            [
                "nested/id",
                "画像/a b.png",
                "+1",
                "0001",
                "4294967295",
                "unknown",
            ],
        ),
        (
            "invalid",
            ["../unknown", "", " 1", "0", "4294967296", "a/b"],
        ),
    ] {
        let inputs = [
            (set.route_var(), route),
            (set.path_var(), path),
            (set.frame_var(), frame),
            (set.width_var(), width),
            (set.height_var(), height),
            (set.scenario_var(), scenario),
        ];
        // One child per row. Each field reads either its supplied name or a
        // name explicitly removed from the child, covering all 64 subsets.
        check(&missing, case, &inputs, || {
            let vars = inputs.map(|(name, value)| var(name, value));
            for mask in 0..64 {
                let source = |bit| {
                    if mask & (1 << bit) == 0 {
                        &missing
                    } else {
                        &set
                    }
                };
                let names = CaptureEnv {
                    route_var: source(0).route_var.clone(),
                    path_var: source(1).path_var.clone(),
                    frame_var: source(2).frame_var.clone(),
                    width_var: source(3).width_var.clone(),
                    height_var: source(4).height_var.clone(),
                    scenario_var: source(5).scenario_var.clone(),
                };
                compare(&names, &vars);
            }

            // Process lookup follows Windows, explicit inputs stay case-sensitive.
            #[cfg(windows)]
            {
                let lower = CaptureEnv::builder()
                    .route_var(set.route_var().to_ascii_lowercase())
                    .unwrap()
                    .build();
                // Windows ignores case during lookup, but errors name the configured variable.
                for names in [&set, &lower] {
                    let expected =
                        Route::from_id(route).map_err(|source| CaptureEnvError::InvalidRoute {
                            var: names.route_var().to_owned(),
                            source,
                        });
                    assert_eq!(names.read_route::<Route>(), expected);
                }
                assert_eq!(lower.reader(&vars).read_route::<Route>(), Ok(Route::Root));
            }

            // All six names are populated in the child. None may leak into
            // an explicit read when its slice omits them.
            let empty = set
                .reader(&[])
                .read_session_with_inputs::<Route, Scenario>()
                .unwrap();
            assert_eq!(empty.into_parts(), (Route::Root, None, None));
            let only_path = [var(set.path_var(), "only.png")];
            let session = set
                .reader(&only_path)
                .read_session_with_inputs::<Route, Scenario>()
                .unwrap();
            assert_eq!(session.route(), Route::Root);
            assert_eq!(session.scenario(), None);
            let capture = session.capture().unwrap();
            assert_eq!(capture.frame(), DEFAULT_CAPTURE_FRAME);
            assert_eq!(capture.size(), Route::Root.spec().default_size());
        });
    }
}

#[cfg(any(unix, windows))]
#[test]
fn os_strings_preserve_directories_and_reject_invalid_file_names_and_text() {
    let env = env("FRAME_CAPTURE_PARITY_OS");
    let directory = PathBuf::from(non_unicode()).join("capture.png");
    let mut filename = non_unicode();
    filename.push(".png");
    for (case, path) in [
        ("directory", directory.as_os_str()),
        ("filename", filename.as_os_str()),
    ] {
        let invalid = non_unicode();
        let inputs = [
            (env.path_var(), path),
            (env.route_var(), invalid.as_os_str()),
            (env.scenario_var(), invalid.as_os_str()),
        ];
        check(&env, case, &inputs, || {
            let vars = inputs.map(|(name, value)| var(name, value));
            compare(&env, &vars);
            let reader = env.reader(&vars);
            let capture = reader.read_capture(PixelSize::new(1, 1));
            if path == directory.as_os_str() {
                assert_eq!(capture.unwrap().unwrap().path(), directory);
            } else {
                assert_eq!(
                    capture,
                    Err(CaptureEnvError::InvalidOutputPath {
                        var: env.path_var().to_owned(),
                        source: CaptureOutputPathError::NotUnicode,
                    })
                );
            }
            assert_eq!(
                reader.read_scenario_id(),
                Err(CaptureEnvError::NotUnicode {
                    var: env.scenario_var().to_owned()
                })
            );
        });
    }
}
