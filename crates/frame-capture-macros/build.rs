use std::{env, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=FRAME_CAPTURE_TOML");
    let Some(path) = env::var_os("FRAME_CAPTURE_TOML").filter(|path| !path.is_empty()) else {
        return;
    };

    // include_str! can only track the selected file. Cargo also rechecks a
    // missing build-script input, so creating the override invalidates the
    // macro even when its name and the fallback file haven't changed.
    // A relative watch starts in this package. Use the invoking directory
    // when available, without changing how the derive resolves the file.
    let path = env::var_os("PWD")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(path);
    if !path.is_dir()
        && let Some(path) = path.to_str()
        && !path.contains(['\r', '\n'])
    {
        println!("cargo::rerun-if-changed={path}");
    }
}
