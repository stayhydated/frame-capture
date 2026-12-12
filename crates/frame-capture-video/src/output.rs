use std::{io, path::Path};

pub(crate) fn validate_output(path: &Path) -> io::Result<()> {
    // Path::extension normalizes trailing separators and "/." components.
    // Check the original spelling before absolutizing the destination.
    if !path.extension().is_some_and(|ext| {
        ext.eq_ignore_ascii_case("mp4")
            && path
                .as_os_str()
                .as_encoded_bytes()
                .ends_with(ext.as_encoded_bytes())
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "video output must end in .mp4",
        ));
    }
    if path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("video output is a directory: {}", path.display()),
        ));
    }
    Ok(())
}
