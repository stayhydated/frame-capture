use super::*;

impl CaptureEnv {
    pub fn frame_capture() -> Self {
        Self::new_unchecked(
            "FRAME_CAPTURE_ROUTE",
            "FRAME_CAPTURE_PATH",
            "FRAME_CAPTURE_FRAME",
            "FRAME_CAPTURE_WIDTH",
            "FRAME_CAPTURE_HEIGHT",
            "FRAME_CAPTURE_SCENARIO",
        )
    }

    pub fn builder() -> CaptureEnvBuilder {
        CaptureEnvBuilder::default()
    }

    /// Construct a capture env from a shared variable prefix.
    ///
    /// # Panics
    ///
    /// Panics when the prefix produces an invalid env var name. Use
    /// [`Self::try_with_prefix`] when invalid prefixes are recoverable input.
    pub fn with_prefix(prefix: impl AsRef<str>) -> Self {
        match Self::try_with_prefix(prefix) {
            Ok(env) => env,
            Err(error) => panic!("capture env prefix must produce valid env var names: {error}"),
        }
    }

    /// Construct a capture env from a shared variable prefix.
    ///
    /// # Errors
    ///
    /// Returns [`ParseCaptureEnvVarError`] when any generated env var name is
    /// empty, contains `=`, or contains NUL.
    pub fn try_with_prefix(prefix: impl AsRef<str>) -> Result<Self, ParseCaptureEnvVarError> {
        Ok(Self::builder().prefix(prefix)?.build())
    }

    pub fn route_var(&self) -> &str {
        self.route_var.as_str()
    }

    pub fn path_var(&self) -> &str {
        self.path_var.as_str()
    }

    pub fn frame_var(&self) -> &str {
        self.frame_var.as_str()
    }

    pub fn width_var(&self) -> &str {
        self.width_var.as_str()
    }

    pub fn height_var(&self) -> &str {
        self.height_var.as_str()
    }

    pub fn scenario_var(&self) -> &str {
        self.scenario_var.as_str()
    }

    /// Read only the supplied variables, including when the slice is empty.
    ///
    /// The reader borrows the inputs. Missing names use the protocol defaults
    /// without consulting the process. Names match exactly on every platform,
    /// including Windows. The last occurrence of a name wins.
    ///
    /// Calling the `read_*` methods directly on [`CaptureEnv`] still uses the
    /// operating system's lookup rules.
    ///
    /// ```
    /// use frame_capture::{CaptureLaunchEnv, PixelSize};
    ///
    /// let launch = CaptureLaunchEnv::builder()
    ///     .route_id("review")?
    ///     .output_path("review.png")?
    ///     .build();
    /// let vars = launch.vars();
    /// let reader = launch.env().reader(&vars);
    /// let size = PixelSize::new(640, 480);
    /// assert_eq!(reader.read_capture(size)?.unwrap().size(), size);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn reader<'a>(&'a self, vars: &'a [CaptureLaunchEnvVar]) -> CaptureEnvReader<'a> {
        CaptureEnvReader {
            env: self,
            vars: Some(vars),
        }
    }

    fn process(&self) -> CaptureEnvReader<'_> {
        CaptureEnvReader {
            env: self,
            vars: None,
        }
    }

    /// Returns whether the process has an output path set, even if its value is invalid.
    pub fn is_capture_requested(&self) -> bool {
        self.process().is_capture_requested()
    }

    /// Reads the selected route from the route env var, or returns the default.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or does not
    /// parse as one of `R`'s route ids.
    pub fn read_route<R: CaptureRoute>(&self) -> Result<R, CaptureEnvError> {
        self.process().read_route()
    }

    /// Reads a route id from the route env var, or returns `default`.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or is not a
    /// valid relative route id.
    pub fn read_route_id_or(
        &self,
        default: &CaptureRouteId,
    ) -> Result<(CaptureRouteId, CaptureRouteSource), CaptureEnvError> {
        self.process().read_route_id_or(default)
    }

    /// Reads the optional selected scenario from the scenario env var.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or does not
    /// parse as one of `S`'s scenario ids.
    pub fn read_scenario<S: CaptureScenario>(&self) -> Result<Option<S>, CaptureEnvError> {
        self.process().read_scenario()
    }

    /// Reads the optional selected scenario id from the scenario env var.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or is not a
    /// valid scenario id.
    pub fn read_scenario_id(&self) -> Result<Option<CaptureScenarioId>, CaptureEnvError> {
        self.process().read_scenario_id()
    }

    /// Reads capture output, frame, and size settings.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when capture env vars are not Unicode,
    /// contain invalid integers, define only one size dimension, use zero
    /// dimensions, or provide an invalid output path.
    pub fn read_capture(
        &self,
        default_size: PixelSize,
    ) -> Result<Option<CaptureConfig>, CaptureEnvError> {
        self.process().read_capture(default_size)
    }

    /// Reads a typed route session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route or capture env vars are invalid.
    pub fn read_session<R: CaptureRoute>(&self) -> Result<CaptureSession<R>, CaptureEnvError> {
        self.process().read_session()
    }

    /// Reads a typed route and scenario input session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route, scenario, or capture env vars are
    /// invalid.
    pub fn read_session_with_scenario<R, S>(
        &self,
    ) -> Result<CaptureInputSession<R, S>, CaptureEnvError>
    where
        R: CaptureRoute,
        S: CaptureScenario,
    {
        self.process().read_session_with_scenario()
    }

    /// Reads a typed route and scenario input session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route, scenario, or capture env vars are
    /// invalid.
    pub fn read_session_with_inputs<R, S>(
        &self,
    ) -> Result<CaptureInputSession<R, S>, CaptureEnvError>
    where
        R: CaptureRoute,
        S: CaptureScenario,
    {
        self.process().read_session_with_inputs()
    }

    fn new_unchecked(
        route_var: &'static str,
        path_var: &'static str,
        frame_var: &'static str,
        width_var: &'static str,
        height_var: &'static str,
        scenario_var: &'static str,
    ) -> Self {
        Self {
            route_var: CaptureEnvVar::new(route_var).expect("static env var must be valid"),
            path_var: CaptureEnvVar::new(path_var).expect("static env var must be valid"),
            frame_var: CaptureEnvVar::new(frame_var).expect("static env var must be valid"),
            width_var: CaptureEnvVar::new(width_var).expect("static env var must be valid"),
            height_var: CaptureEnvVar::new(height_var).expect("static env var must be valid"),
            scenario_var: CaptureEnvVar::new(scenario_var).expect("static env var must be valid"),
        }
    }
}

impl Default for CaptureEnv {
    fn default() -> Self {
        Self::frame_capture()
    }
}

/// Reads capture settings using the names configured on a [`CaptureEnv`].
///
/// Use [`CaptureEnv::reader`] for an isolated set of inputs such as the
/// variables produced by [`CaptureLaunchEnv::vars`].
#[derive(Clone, Copy)]
pub struct CaptureEnvReader<'a> {
    env: &'a CaptureEnv,
    vars: Option<&'a [CaptureLaunchEnvVar]>,
}

impl CaptureEnvReader<'_> {
    fn value(&self, name: &str) -> Option<Cow<'_, OsStr>> {
        match self.vars {
            None => env::var_os(name).map(Cow::Owned),
            Some(vars) => vars
                .iter()
                .rev()
                .find(|var| var.name() == name)
                .map(|var| Cow::Borrowed(var.value())),
        }
    }

    fn read_string(&self, name: &str) -> Result<Option<Cow<'_, str>>, CaptureEnvError> {
        let Some(value) = self.value(name) else {
            return Ok(None);
        };
        match value {
            Cow::Owned(value) => value.into_string().ok().map(Cow::Owned),
            Cow::Borrowed(value) => value.to_str().map(Cow::Borrowed),
        }
        .map(Some)
        .ok_or_else(|| CaptureEnvError::NotUnicode {
            var: name.to_owned(),
        })
    }

    /// Returns whether an output path is present, even if its value is invalid.
    pub fn is_capture_requested(&self) -> bool {
        self.value(self.env.path_var()).is_some()
    }

    /// Reads the selected route from the route env var, or returns the default.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or does not
    /// parse as one of `R`'s route ids.
    pub fn read_route<R: CaptureRoute>(&self) -> Result<R, CaptureEnvError> {
        let Some(value) = self.read_string(&self.env.route_var)? else {
            return Ok(R::DEFAULT);
        };

        R::from_id(&value).map_err(|source| CaptureEnvError::InvalidRoute {
            var: self.env.route_var.to_string(),
            source,
        })
    }

    /// Reads a route id from the route env var, or returns `default`.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or is not a
    /// valid relative route id.
    pub fn read_route_id_or(
        &self,
        default: &CaptureRouteId,
    ) -> Result<(CaptureRouteId, CaptureRouteSource), CaptureEnvError> {
        let Some(value) = self.read_string(&self.env.route_var)? else {
            return Ok((default.clone(), CaptureRouteSource::Default));
        };

        CaptureRouteId::new(value)
            .map(|id| (id, CaptureRouteSource::Env))
            .map_err(|source| CaptureEnvError::InvalidRouteId {
                var: self.env.route_var.to_string(),
                source,
            })
    }

    /// Reads the optional selected scenario from the scenario env var.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or does not
    /// parse as one of `S`'s scenario ids.
    pub fn read_scenario<S: CaptureScenario>(&self) -> Result<Option<S>, CaptureEnvError> {
        let Some(value) = self.read_string(&self.env.scenario_var)? else {
            return Ok(None);
        };

        S::from_id(&value)
            .map(Some)
            .map_err(|source| CaptureEnvError::InvalidScenario {
                var: self.env.scenario_var.to_string(),
                source,
            })
    }

    /// Reads the optional selected scenario id from the scenario env var.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when the env var is not Unicode or is not a
    /// valid scenario id.
    pub fn read_scenario_id(&self) -> Result<Option<CaptureScenarioId>, CaptureEnvError> {
        self.read_optional_scenario_id(&self.env.scenario_var)
    }

    /// Reads capture output, frame, and size settings.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when capture env vars are not Unicode,
    /// contain invalid integers, define only one size dimension, use zero
    /// dimensions, or provide an invalid output path.
    pub fn read_capture(
        &self,
        default_size: PixelSize,
    ) -> Result<Option<CaptureConfig>, CaptureEnvError> {
        let Some(path) = self.value(self.env.path_var()) else {
            return Ok(None);
        };

        let frame = self.read_optional_frame(&self.env.frame_var, DEFAULT_CAPTURE_FRAME)?;
        let size = self.read_size(default_size)?;

        CaptureConfig::try_new(PathBuf::from(path.into_owned()), frame, size)
            .map(Some)
            .map_err(|source| CaptureEnvError::InvalidOutputPath {
                var: self.env.path_var.to_string(),
                source,
            })
    }

    /// Reads a typed route session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route or capture env vars are invalid.
    pub fn read_session<R: CaptureRoute>(&self) -> Result<CaptureSession<R>, CaptureEnvError> {
        let route = self.read_route::<R>()?;
        let capture = self.read_capture(route.spec().default_size())?;

        Ok(CaptureSession::new(route, capture))
    }

    /// Reads a typed route and scenario input session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route, scenario, or capture env vars are
    /// invalid.
    pub fn read_session_with_scenario<R, S>(
        &self,
    ) -> Result<CaptureInputSession<R, S>, CaptureEnvError>
    where
        R: CaptureRoute,
        S: CaptureScenario,
    {
        self.read_session_with_inputs::<R, S>()
    }

    /// Reads a typed route and scenario input session from the capture environment.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureEnvError`] when route, scenario, or capture env vars are
    /// invalid.
    pub fn read_session_with_inputs<R, S>(
        &self,
    ) -> Result<CaptureInputSession<R, S>, CaptureEnvError>
    where
        R: CaptureRoute,
        S: CaptureScenario,
    {
        let session = self.read_session::<R>()?;
        let scenario = self.read_scenario::<S>()?;
        let route = *session.route();
        let capture = session.into_capture();

        Ok(CaptureInputSession::new(route, capture, scenario))
    }

    fn read_size(&self, default_size: PixelSize) -> Result<PixelSize, CaptureEnvError> {
        match (
            self.read_string(&self.env.width_var)?,
            self.read_string(&self.env.height_var)?,
        ) {
            (Some(width), Some(height)) => Ok(PixelSize::new(
                parse_dimension(&self.env.width_var, &width)?,
                parse_dimension(&self.env.height_var, &height)?,
            )),
            (None, None) => Ok(default_size),
            _ => Err(CaptureEnvError::PartialSize {
                width_var: self.env.width_var.to_string(),
                height_var: self.env.height_var.to_string(),
            }),
        }
    }

    fn read_optional_frame(
        &self,
        var: &CaptureEnvVar,
        default: CaptureFrame,
    ) -> Result<CaptureFrame, CaptureEnvError> {
        let Some(value) = self.read_string(var)? else {
            return Ok(default);
        };

        value.parse().map_err(|error| match error {
            ParseCaptureFrameError::Invalid { value } => CaptureEnvError::InvalidInteger {
                var: var.to_string(),
                value,
            },
            ParseCaptureFrameError::Zero => CaptureEnvError::ZeroDimension {
                var: var.to_string(),
            },
        })
    }

    fn read_optional_state_id(
        &self,
        var: &CaptureEnvVar,
    ) -> Result<Option<CaptureStateId>, CaptureEnvError> {
        self.read_string(var)?
            .map(CaptureStateId::new)
            .transpose()
            .map_err(|source| CaptureEnvError::InvalidStateId {
                var: var.to_string(),
                source,
            })
    }

    fn read_optional_scenario_id(
        &self,
        var: &CaptureEnvVar,
    ) -> Result<Option<CaptureScenarioId>, CaptureEnvError> {
        self.read_optional_state_id(var)
            .map(|id| id.map(CaptureScenarioId::from))
    }
}

fn parse_dimension(var: &str, value: &str) -> Result<u32, CaptureEnvError> {
    let dimension = value
        .parse::<u32>()
        .map_err(|_| CaptureEnvError::InvalidInteger {
            var: var.to_owned(),
            value: value.to_owned(),
        })?;

    if dimension == 0 {
        return Err(CaptureEnvError::ZeroDimension {
            var: var.to_owned(),
        });
    }

    Ok(dimension)
}
