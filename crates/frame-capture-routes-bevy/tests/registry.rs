use std::{cell::Cell, process::Command};

use frame_capture_routes_bevy::{
    App, BevyCaptureRegistryEnvExt as _, CaptureEnv, CaptureRouteId, PixelSize, RegisteredRoute,
    RouteSpec, registered_route,
};

#[cfg(feature = "macros")]
use frame_capture_routes_bevy::{registered_route_for_key, registered_routes};

std::thread_local! {
    static INSTALLS: Cell<usize> = const { Cell::new(0) };
}

#[cfg_attr(feature = "macros", frame_capture_routes_bevy::capture_route(
    id = "registry/root",
    key = RegistryRootRoute,
    title = "Registry Root",
    size = "640x480"
))]
fn install_root(_: &mut App) {
    INSTALLS.with(|installs| installs.set(installs.get() + 1));
}

#[cfg(not(feature = "macros"))]
inventory::submit! {
    RegisteredRoute::new(
        RouteSpec::new("registry/root", "Registry Root", PixelSize::new(640, 480)),
        install_root,
    )
}

#[cfg(feature = "macros")]
#[frame_capture_routes_bevy::capture_route(
    id = "registry/review",
    title = "Registry Review",
    width = 320,
    height = 240
)]
fn install_review(_: &mut App) {}

#[cfg(feature = "macros")]
#[frame_capture_routes_bevy::capture_route]
fn registry_conventional(_: &mut App) {}

#[cfg(feature = "macros")]
#[test]
fn registers_route_specs() {
    let routes = registered_routes();
    assert!(
        routes
            .iter()
            .any(|route| route.spec().id() == "registry/root")
    );
    assert!(
        routes
            .iter()
            .any(|route| route.spec().id() == "registry/review")
    );

    let route = registered_route(&route_id("registry/review")).unwrap();
    assert_eq!(route.spec().title(), "Registry Review");
    assert_eq!(route.spec().default_size(), PixelSize::new(320, 240));

    let route = registered_route(&route_id("registry_conventional")).unwrap();
    assert_eq!(route.spec().title(), "RegistryConventional");
    assert_eq!(route.spec().default_size(), PixelSize::new(1920, 1080));
}

#[test]
fn registered_route_installs_page() {
    let route = registered_route(&route_id("registry/root")).unwrap();
    let mut app = App::new();
    let before = INSTALLS.with(Cell::get);
    route.install(&mut app);

    assert_eq!(INSTALLS.with(Cell::get), before + 1);
}

#[test]
fn env_reads_registered_session() {
    check_env(&[], |env| {
        let root = route_id("registry/root");
        let session = env.read_registered_session(&root).unwrap();
        assert_eq!(session.spec().id(), "registry/root");
        assert!(!session.is_capture());
        session.install(&mut App::new());
        assert_eq!(env.read_registered_capture(&root).unwrap(), None);
    });
}

#[cfg(feature = "macros")]
#[test]
fn typed_route_key_reads_registered_session() {
    let route = registered_route_for_key::<RegistryRootRoute>().unwrap();
    assert_eq!(route.spec().id(), "registry/root");

    let route = registered_route_for_key::<RegistryConventionalRoute>().unwrap();
    assert_eq!(route.spec().id(), "registry_conventional");

    check_env(&[], |env| {
        let session = env
            .read_registered_session_for::<RegistryRootRoute>()
            .unwrap();
        assert_eq!(session.spec().id(), "registry/root");
    });
}

#[test]
fn validates_registered_route_ids_are_unique() {
    frame_capture_routes_bevy::validate_registered_routes().unwrap();
}

#[test]
fn manually_constructed_bevy_route_exposes_spec_and_installer() {
    let route = RegisteredRoute::new(
        RouteSpec::new("manual", "Manual", PixelSize::new(40, 30)),
        |_: &mut App| {},
    );
    assert_eq!(route.spec().id(), "manual");
    route.install(&mut App::new());
}

#[test]
fn bevy_registered_capture_session_exposes_capture_config() {
    let inputs = [
        ("FRAME_CAPTURE_PATH", "capture.png"),
        ("FRAME_CAPTURE_FRAME", "2"),
    ];
    check_env(&inputs, |env| {
        let session = env
            .read_registered_session(&route_id("registry/root"))
            .unwrap();
        assert!(session.is_capture());
        assert_eq!(session.route().spec().id(), "registry/root");
        assert_eq!(session.capture().unwrap().frame().get(), 2);
        assert!(
            env.read_registered_capture(&route_id("registry/root"))
                .unwrap()
                .is_some()
        );
        #[cfg(feature = "macros")]
        assert!(
            env.read_registered_capture_for::<RegistryRootRoute>()
                .unwrap()
                .is_some()
        );
        assert_eq!(session.into_capture().unwrap().frame().get(), 2);
    });
}

fn route_id(value: &str) -> CaptureRouteId {
    CaptureRouteId::new(value).unwrap()
}

// Re-run just this test with known inputs, without mutating the parallel test process.
fn check_env(inputs: &[(&str, &str)], check: impl FnOnce(&CaptureEnv)) {
    const CHILD: &str = "FRAME_CAPTURE_REGISTRY_TEST_CHILD";
    let thread = std::thread::current();
    let name = thread.name().expect("libtest names the test thread");
    let env = CaptureEnv::frame_capture();
    if std::env::var(CHILD).as_deref() == Ok(name) {
        check(&env);
        eprintln!("{name}");
        return;
    }

    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env_remove(env.route_var())
        .env_remove(env.path_var())
        .env_remove(env.frame_var())
        .env_remove(env.width_var())
        .env_remove(env.height_var())
        .env_remove(env.scenario_var())
        .envs(inputs.iter().copied())
        .env(CHILD, name)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stderr.lines().any(|line| line == name),
        "{stderr}"
    );
}
