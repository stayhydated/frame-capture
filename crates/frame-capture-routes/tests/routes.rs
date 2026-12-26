use std::{cell::Cell, ffi::OsStr, process::Command};

use frame_capture_routes::{
    CaptureEnv, CaptureRouteId, CaptureRouteRegistration, CaptureRoutesEnvExt as _, PixelSize,
    RegisteredRoute, RegisteredRouteError, RegisteredRouteKey, RouteSpec,
    read_registered_session_for, registered_route, registered_route_for, registered_routes_for,
    validate_registered_routes_for,
};

#[cfg(feature = "macros")]
use frame_capture_routes::{
    CaptureRoute as _, CaptureScenario as _, registered_route_for_key, registered_routes,
};

std::thread_local! {
    static INSTALLS: Cell<usize> = const { Cell::new(0) };
}

#[cfg(feature = "macros")]
#[derive(frame_capture_routes::CaptureRouteRoutes, Clone, Copy, Debug, Eq, PartialEq)]
#[capture_route(default = Dashboard, size = "960x540")]
enum TypedRoute {
    #[capture_route(id = "typed/dashboard", title = "Typed Dashboard")]
    Dashboard,
    #[capture_route(id = "typed/review", title = "Typed Review")]
    Review,
}

#[cfg(feature = "macros")]
#[derive(frame_capture_routes::CaptureScenarioRoutes, Clone, Copy, Debug, Eq, PartialEq)]
enum TypedScenario {
    Loaded,
}

#[cfg_attr(feature = "macros", frame_capture_routes::capture_route(
    id = "registry/root",
    key = RegistryRootRoute,
    title = "Registry Root",
    size = "640x480"
))]
fn install_root() {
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
#[frame_capture_routes::capture_route(
    id = "registry/review",
    title = "Registry Review",
    width = 320,
    height = 240
)]
fn install_review() {}

#[cfg(feature = "macros")]
#[frame_capture_routes::capture_route]
fn registry_conventional() {}

#[cfg(feature = "macros")]
#[frame_capture_routes::capture_route(size = "640x480")]
fn _2d_preview() {}

struct DuplicateRegistration(RouteSpec);

impl CaptureRouteRegistration for DuplicateRegistration {
    fn spec(&self) -> RouteSpec {
        self.0
    }
}

frame_capture_routes::__private::inventory::collect!(DuplicateRegistration);
frame_capture_routes::__private::inventory::submit! {
    DuplicateRegistration(RouteSpec::new("duplicate", "Duplicate A", PixelSize::new(10, 10)))
}
frame_capture_routes::__private::inventory::submit! {
    DuplicateRegistration(RouteSpec::new("duplicate", "Duplicate B", PixelSize::new(20, 20)))
}

struct EmptyRegistration;

impl CaptureRouteRegistration for EmptyRegistration {
    fn spec(&self) -> RouteSpec {
        unreachable!("the empty inventory has no route values")
    }
}

frame_capture_routes::__private::inventory::collect!(EmptyRegistration);

struct InvalidRouteKey;

impl RegisteredRouteKey for InvalidRouteKey {
    const ID: &'static str = "../invalid";
}

#[cfg(feature = "macros")]
#[test]
fn facade_reexports_typed_route_derive() {
    check_env(&[], |env| {
        let session = env.read_session::<TypedRoute>().unwrap();
        assert_eq!(*session.route(), TypedRoute::Dashboard);
    });
    assert_eq!(
        TypedRoute::ROUTES,
        &[TypedRoute::Dashboard, TypedRoute::Review]
    );
    assert_eq!(TypedRoute::Review.id(), "typed/review");
    assert_eq!(TypedRoute::Review.spec().title(), "Typed Review");
    assert_eq!(
        TypedRoute::Review.spec().default_size(),
        PixelSize::new(960, 540)
    );
    assert_eq!(TypedScenario::Loaded.id(), "loaded");
}

#[cfg(feature = "macros")]
#[test]
fn reader_accepts_launch_vars_with_custom_names_without_a_child_process() {
    use frame_capture_routes::prelude::{CaptureEnvReader, CaptureLaunchEnv};

    let launch = CaptureLaunchEnv::builder()
        .env(CaptureEnv::with_prefix("APP"))
        .route_id(TypedRoute::Review.id())
        .unwrap()
        .scenario_id(TypedScenario::Loaded.id())
        .unwrap()
        .output_path("review.png")
        .unwrap()
        .frame(2)
        .unwrap()
        .build();
    let vars = launch.vars();
    let reader: CaptureEnvReader<'_> = launch.env().reader(&vars);
    let session = reader
        .read_session_with_scenario::<TypedRoute, TypedScenario>()
        .unwrap();
    assert_eq!(session.route(), TypedRoute::Review);
    assert_eq!(session.scenario(), Some(TypedScenario::Loaded));
    let capture = session.capture().unwrap();
    assert_eq!(capture.path(), std::path::Path::new("review.png"));
    assert_eq!(capture.frame().get(), 2);
    assert_eq!(capture.size(), TypedRoute::Review.spec().default_size());
}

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
    let before = INSTALLS.with(Cell::get);
    route.install();

    assert_eq!(INSTALLS.with(Cell::get), before + 1);
}

#[test]
fn env_reads_registered_session() {
    check_env(&[], |env| {
        let root = route_id("registry/root");
        let session = env.read_registered_session(&root).unwrap();
        assert_eq!(session.spec().id(), "registry/root");
        assert!(!session.is_capture());
        session.install();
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

    let route = registered_route_for_key::<_2dPreviewRoute>().unwrap();
    assert_eq!(route.spec().id(), "2d_preview");

    check_env(&[], |env| {
        let session = env
            .read_registered_session_for::<RegistryRootRoute>()
            .unwrap();
        assert_eq!(session.spec().id(), "registry/root");
    });
}

#[test]
fn validates_registered_route_ids_are_unique() {
    frame_capture_routes::validate_registered_routes().unwrap();
}

#[test]
fn manually_constructed_route_exposes_spec_and_installer() {
    let route = RegisteredRoute::new(
        RouteSpec::new("manual", "Manual", PixelSize::new(40, 30)),
        || {},
    );
    assert_eq!(route.spec().id(), "manual");
    route.install();
}

#[test]
fn registered_capture_session_exposes_capture_config() {
    let inputs = [
        ("FRAME_CAPTURE_PATH", OsStr::new("capture.png")),
        ("FRAME_CAPTURE_FRAME", OsStr::new("3")),
        ("FRAME_CAPTURE_WIDTH", OsStr::new("320")),
        ("FRAME_CAPTURE_HEIGHT", OsStr::new("200")),
    ];
    check_env(&inputs, |env| {
        let session = env
            .read_registered_session(&route_id("registry/root"))
            .unwrap();
        assert!(session.is_capture());
        assert_eq!(session.spec().id(), "registry/root");
        assert_eq!(session.route().spec().title(), "Registry Root");
        assert_eq!(session.capture().unwrap().frame().get(), 3);
        assert_eq!(session.capture().unwrap().size(), PixelSize::new(320, 200));
        assert_eq!(
            env.read_registered_capture(&route_id("registry/root"))
                .unwrap()
                .unwrap()
                .size(),
            PixelSize::new(320, 200)
        );
        #[cfg(feature = "macros")]
        assert!(
            env.read_registered_capture_for::<RegistryRootRoute>()
                .unwrap()
                .is_some()
        );
        assert_eq!(session.into_capture().unwrap().frame().get(), 3);
    });
}

#[test]
fn generic_registry_helpers_report_missing_duplicate_and_invalid_routes() {
    let missing = route_id("missing");
    assert!(matches!(
        registered_route(&missing),
        Err(RegisteredRouteError::MissingRoute { .. })
    ));

    assert_eq!(registered_routes_for::<DuplicateRegistration>().len(), 2);
    assert!(matches!(
        validate_registered_routes_for::<DuplicateRegistration>(),
        Err(RegisteredRouteError::DuplicateRoute { .. })
    ));
    assert!(matches!(
        registered_route_for::<DuplicateRegistration>(&route_id("duplicate")),
        Err(RegisteredRouteError::DuplicateRoute { .. })
    ));
    assert!(matches!(
        frame_capture_routes::registered_route_key_id::<InvalidRouteKey>(),
        Err(RegisteredRouteError::InvalidRouteId { .. })
    ));

    check_env(&[], |env| {
        assert!(matches!(
            read_registered_session_for::<EmptyRegistration>(env, &missing),
            Err(RegisteredRouteError::MissingRoute { .. })
        ));
    });
}

#[test]
fn registered_env_translates_missing_route() {
    check_env(
        &[("FRAME_CAPTURE_ROUTE", OsStr::new("registry/missing"))],
        |env| {
            assert!(matches!(
                env.read_registered_session(&route_id("registry/root")),
                Err(RegisteredRouteError::InvalidRoute { .. })
            ));
        },
    );
}

#[test]
fn registered_env_translates_invalid_id() {
    check_env(
        &[("FRAME_CAPTURE_ROUTE", OsStr::new("../invalid"))],
        |env| {
            assert!(matches!(
                env.read_registered_session(&route_id("registry/root")),
                Err(RegisteredRouteError::InvalidRouteId { .. })
            ));
        },
    );
}

#[cfg(unix)]
#[test]
fn registered_env_translates_non_unicode_route() {
    use std::os::unix::ffi::OsStrExt as _;

    check_env(
        &[("FRAME_CAPTURE_ROUTE", OsStr::from_bytes(&[0xff]))],
        |env| {
            assert!(matches!(
                env.read_registered_session(&route_id("registry/root")),
                Err(RegisteredRouteError::Env(_))
            ));
        },
    );
}

fn route_id(value: &str) -> CaptureRouteId {
    CaptureRouteId::new(value).unwrap()
}

// Re-run just this test with known inputs, without mutating the parallel test process.
fn check_env(inputs: &[(&str, &OsStr)], check: impl FnOnce(&CaptureEnv)) {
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
