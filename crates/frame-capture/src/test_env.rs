//! Run each input case through the public readers in a fresh process.

use std::{env, ffi::OsStr, process::Command, thread};

use crate::CaptureEnv;

pub(crate) const NO_INPUTS: &[(&str, &str)] = &[];

pub(crate) fn check(
    env: &CaptureEnv,
    case: &str,
    inputs: &[(&str, impl AsRef<OsStr>)],
    assertions: impl FnOnce(),
) {
    const CASE: &str = "FRAME_CAPTURE_UNIT_TEST_CASE";
    let thread = thread::current();
    let test = thread.name().expect("libtest names the test thread");
    // Re-enter only the selected test. Confirm the case actually ran rather
    // than relying on libtest's successful exit when a filter matches nothing.
    let key = format!("{test}/{case}");
    if let Ok(selected) = env::var(CASE)
        && selected
            .split_once('/')
            .is_some_and(|(name, _)| name == test)
    {
        if selected == key {
            assertions();
            eprintln!("{key}");
        }
        return;
    }

    let mut command = Command::new(env::current_exe().unwrap());
    for name in [
        env.route_var(),
        env.path_var(),
        env.frame_var(),
        env.width_var(),
        env.height_var(),
        env.scenario_var(),
    ] {
        command.env_remove(name);
    }
    let output = command
        .args(["--exact", test, "--nocapture"])
        .env(CASE, &key)
        .envs(inputs.iter().map(|(name, value)| (name, value)))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stderr.lines().any(|line| line == key),
        "{key}: {stderr}{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
