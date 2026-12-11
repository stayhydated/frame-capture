use super::*;

pub(super) fn load_shared_size(
    shared_size: &mut Option<SharedSize>,
    span: &Ident,
) -> Result<SharedSize> {
    if let Some(size) = shared_size {
        return Ok(size.clone());
    }

    let size = read_shared_size(
        env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from),
        env::var_os("FRAME_CAPTURE_TOML").map(PathBuf::from),
        span,
    )?;
    *shared_size = Some(size.clone());
    Ok(size)
}

pub(super) fn read_shared_size(
    manifest_dir: Option<PathBuf>,
    explicit: Option<PathBuf>,
    span: &Ident,
) -> Result<SharedSize> {
    let path = find_toml_path(manifest_dir, explicit).ok_or_else(|| {
        Error::custom(format!(
            "`size` was omitted, but no `{}` file was found from CARGO_MANIFEST_DIR upward",
            frame_capture_toml::DEFAULT_FILE_NAME
        ))
        .with_span(span)
    })?;
    let source = fs::read_to_string(&path)
        .map_err(|error| Error::custom(format!("{}: {error}", path.display())).with_span(span))?;
    let config = frame_capture_toml::CaptureToml::parse(&source)
        .map_err(|error| Error::custom(format!("{}: {error}", path.display())).with_span(span))?;
    Ok(SharedSize {
        width: config.default_size.width(),
        height: config.default_size.height(),
        path: path.display().to_string(),
    })
}

fn find_toml_path(manifest_dir: Option<PathBuf>, explicit: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(path) = explicit.filter(|path| path.is_file()) {
        return Some(path.canonicalize().unwrap_or(path));
    }

    manifest_dir?
        .ancestors()
        .map(|dir| dir.join(frame_capture_toml::DEFAULT_FILE_NAME))
        .find(|path| path.is_file())
        .map(|path| path.canonicalize().unwrap_or(path))
}

pub(super) fn toml_dependency_tokens(
    paths: impl IntoIterator<Item = Option<String>>,
) -> TokenStream2 {
    toml_dependencies(paths, env::var("FRAME_CAPTURE_TOML"))
}

pub(super) fn toml_dependencies(
    paths: impl IntoIterator<Item = Option<String>>,
    override_var: std::result::Result<String, env::VarError>,
) -> TokenStream2 {
    let paths = paths.into_iter().flatten().collect::<BTreeSet<_>>();
    if paths.is_empty() {
        return TokenStream2::new();
    }
    let paths = paths
        .into_iter()
        .map(|path| LitStr::new(&path, proc_macro2::Span::call_site()));

    // Cargo tracks the selected file through include_str!, but changing which
    // file the macro selects also needs an environment dependency.
    // option_env! rejects non-Unicode values, even a missing override path
    // for which discovery successfully fell back to a parent file.
    let track_override = match override_var {
        Err(env::VarError::NotUnicode(_)) => TokenStream2::new(),
        _ => quote! {
            const _: ::core::option::Option<&str> = ::core::option_env!("FRAME_CAPTURE_TOML");
        },
    };
    quote! {
        #track_override
        #(const _: &str = include_str!(#paths);)*
    }
}

pub(super) fn parse_size_lit(value: &str, span: &Ident) -> Result<(u32, u32)> {
    let size = frame_capture_toml::parse_size(value).map_err(|error| {
        let message = match error {
            frame_capture_toml::ParseSizeError::MissingSeparator => "size must use WIDTHxHEIGHT",
            frame_capture_toml::ParseSizeError::InvalidWidth => {
                "size width must be a positive integer"
            },
            frame_capture_toml::ParseSizeError::InvalidHeight => {
                "size height must be a positive integer"
            },
            frame_capture_toml::ParseSizeError::ZeroWidth
            | frame_capture_toml::ParseSizeError::ZeroHeight => {
                "size dimensions must be greater than zero"
            },
        };
        Error::custom(message).with_span(span)
    })?;

    Ok((size.width(), size.height()))
}

pub(super) fn parse_u32_lit(value: u32, span: &Ident) -> Result<u32> {
    if value == 0 {
        return Err(Error::custom("route dimensions must be greater than zero").with_span(span));
    }

    Ok(value)
}
