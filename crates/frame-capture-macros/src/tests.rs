use super::{routes::RouteSize, *};
use std::{
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

fn span() -> Ident {
    Ident::new("Route", proc_macro2::Span::call_site())
}

fn write_default_size_toml(path: &Path, width: u32, height: u32) {
    let source = format!("[default_size]\nwidth = {width}\nheight = {height}\n");
    fs::write(path, source).unwrap();
}

fn temp_root(test_name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = env::temp_dir()
        .join("frame-capture-macros-tests")
        .join(format!("{test_name}-{}-{nanos}", process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().unwrap()
}

#[test]
fn explicit_toml_takes_precedence_over_parent() {
    let root = temp_root("explicit_capture_toml");
    let manifest_dir = root.join("manifest");
    let root_toml = root.join("frame-capture.toml");
    let explicit_toml = root.join("custom.toml");

    fs::create_dir_all(&manifest_dir).unwrap();
    write_default_size_toml(&root_toml, 1920, 1080);
    write_default_size_toml(&explicit_toml, 1600, 900);

    let size = read_shared_size(Some(manifest_dir), Some(explicit_toml.clone()), &span()).unwrap();
    assert_eq!(
        size.path,
        explicit_toml.canonicalize().unwrap().to_string_lossy()
    );
    assert_eq!((size.width, size.height), (1600, 900));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn macro_prefers_manifest_local_toml_over_root() {
    let root = temp_root("manifest_local_toml");
    let workspace = root.join("workspace");
    let manifest_dir = workspace.join("examples").join("bevy");
    let workspace_toml = workspace.join(frame_capture_toml::DEFAULT_FILE_NAME);
    let local_toml = manifest_dir.join(frame_capture_toml::DEFAULT_FILE_NAME);

    fs::create_dir_all(&manifest_dir).unwrap();
    write_default_size_toml(&workspace_toml, 1920, 1080);
    write_default_size_toml(&local_toml, 1365, 769);

    let size = read_shared_size(Some(manifest_dir), None, &span()).unwrap();
    assert_eq!(
        size.path,
        local_toml.canonicalize().unwrap().to_string_lossy()
    );
    assert_eq!((size.width, size.height), (1365, 769));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn macro_falls_back_to_root_toml_when_override_missing() {
    let root = temp_root("manifest_root_toml");
    let workspace = root.join("workspace");
    let manifest_dir = workspace.join("examples").join("bevy");
    let workspace_toml = workspace.join(frame_capture_toml::DEFAULT_FILE_NAME);

    fs::create_dir_all(&manifest_dir).unwrap();
    write_default_size_toml(&workspace_toml, 1400, 780);

    for explicit in [None, Some(root.join("missing.toml"))] {
        let size = read_shared_size(Some(manifest_dir.clone()), explicit, &span()).unwrap();
        assert_eq!(
            size.path,
            workspace_toml.canonicalize().unwrap().to_string_lossy()
        );
        assert_eq!((size.width, size.height), (1400, 780));
    }

    let _ = fs::remove_dir_all(root);
}

#[test]
fn macro_reports_missing_toml_and_partial_dimensions() {
    let root = temp_root("missing_toml");
    let manifest_dir = root.join("manifest");
    fs::create_dir_all(&manifest_dir).unwrap();

    let span = span();
    assert!(read_shared_size(Some(manifest_dir), None, &span).is_err());
    assert!(RouteSize::from_parts(None, Some(10), None, &span).is_err());
    assert!(RouteSize::from_parts(Some(10), None, None, &span).is_err());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn only_shared_sizes_track_the_toml_override_and_selected_file() {
    assert!(toml_dependencies([None], Ok("unused.toml".into())).is_empty());

    let file = Some("custom.toml".to_owned());
    let files = [None, file.clone(), file];
    let expected = quote! {
        const _: ::core::option::Option<&str> = ::core::option_env!("FRAME_CAPTURE_TOML");
        const _: &str = include_str!("custom.toml");
    };
    for value in [Err(env::VarError::NotPresent), Ok("custom.toml".into())] {
        assert_eq!(
            toml_dependencies(files.clone(), value).to_string(),
            expected.to_string()
        );
    }
}

#[cfg(unix)]
#[test]
fn non_unicode_override_still_tracks_the_fallback_file() {
    use std::os::unix::ffi::OsStringExt as _;

    let invalid = std::ffi::OsString::from_vec(vec![0xff]);
    let dependencies = toml_dependencies(
        [Some("fallback.toml".into())],
        Err(env::VarError::NotUnicode(invalid)),
    );
    let expected = quote! { const _: &str = include_str!("fallback.toml"); };
    assert_eq!(dependencies.to_string(), expected.to_string());
}

#[test]
#[ignore = "runs two incremental Cargo builds via just test-config"]
fn newly_created_override_replaces_the_fallback() {
    let root = temp_root("new_override");
    let path = root.join("override.toml");
    let check_route = || {
        let status = process::Command::new(env!("CARGO"))
            .args([
                "test",
                "--locked",
                "-p",
                "frame-capture",
                "--test",
                "capture_route",
            ])
            .env("FRAME_CAPTURE_TOML", &path)
            .status()
            .unwrap();
        assert!(status.success());
    };

    check_route();
    write_default_size_toml(&path, 1234, 567);
    check_route();
    fs::remove_dir_all(root).unwrap();
}
