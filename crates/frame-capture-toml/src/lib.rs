//! TOML parsing helpers for shared `frame-capture` defaults.
//!
//! This crate parses package-local `frame-capture.toml` files for proc macros.
//! The accepted shape is an explicit `[default_size]` table with positive
//! integer `width` and `height` values.

use std::num::NonZeroU32;

use serde::Deserialize;
use thiserror::Error;

pub const DEFAULT_FILE_NAME: &str = "frame-capture.toml";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PixelSize {
    width: NonZeroU32,
    height: NonZeroU32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CaptureToml {
    pub default_size: PixelSize,
}

#[derive(Debug, Default, Deserialize)]
struct RawCaptureSize {
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Debug, Error)]
pub enum CaptureTomlError {
    #[error("{0}")]
    Toml(#[from] toml::de::Error),
    #[error("expected `default_size.width` and `default_size.height`")]
    MissingDefaultSize,
    #[error("{key} must be explicit `width` and `height` keys")]
    InvalidSizeFormat { key: &'static str },
    #[error("{key} must be a positive integer")]
    InvalidWidth { key: &'static str },
    #[error("{key} must be a positive integer")]
    InvalidHeight { key: &'static str },
}

#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum ParseSizeError {
    #[error("size must use WIDTHxHEIGHT")]
    MissingSeparator,
    #[error("size width must be a positive integer")]
    InvalidWidth,
    #[error("size height must be a positive integer")]
    InvalidHeight,
    #[error("size width must be greater than zero")]
    ZeroWidth,
    #[error("size height must be greater than zero")]
    ZeroHeight,
}

impl PixelSize {
    /// Creates a positive pixel size.
    ///
    /// # Panics
    ///
    /// Panics when either dimension is zero. Use [`Self::try_new`] when zero is
    /// recoverable input.
    pub const fn new(width: u32, height: u32) -> Self {
        match Self::try_new(width, height) {
            Some(size) => size,
            None => panic!("pixel size dimensions must be greater than zero"),
        }
    }

    pub const fn try_new(width: u32, height: u32) -> Option<Self> {
        let Some(width) = NonZeroU32::new(width) else {
            return None;
        };
        let Some(height) = NonZeroU32::new(height) else {
            return None;
        };

        Some(Self { width, height })
    }

    pub const fn width(self) -> u32 {
        self.width.get()
    }

    pub const fn height(self) -> u32 {
        self.height.get()
    }
}

impl CaptureToml {
    /// Parses a `frame-capture.toml` document.
    ///
    /// # Errors
    ///
    /// Returns [`CaptureTomlError`] when the source is invalid TOML, omits
    /// the `default_size` table, uses positional dimensions, omits a required
    /// dimension, or uses a zero dimension.
    pub fn parse(source: &str) -> Result<Self, CaptureTomlError> {
        let mut document = toml::de::DeTable::parse(source)?.into_inner();
        let value = document
            .remove("default_size")
            .ok_or(CaptureTomlError::MissingDefaultSize)?;
        // Serde's derived struct also accepts positional arrays such as [640, 480].
        if !value.get_ref().is_table() {
            return Err(CaptureTomlError::InvalidSizeFormat {
                key: "default_size",
            });
        }
        let size = RawCaptureSize::deserialize(toml::de::ValueDeserializer::from(value)).map_err(
            |mut error| {
                error.set_input(Some(source));
                error
            },
        )?;
        let default_size = validate_size(size)?;

        Ok(Self { default_size })
    }
}

fn validate_size(size: RawCaptureSize) -> Result<PixelSize, CaptureTomlError> {
    let width = size.width.ok_or(CaptureTomlError::InvalidWidth {
        key: "default_size.width",
    })?;
    let height = size.height.ok_or(CaptureTomlError::InvalidHeight {
        key: "default_size.height",
    })?;

    match <[NonZeroU32; 2]>::try_from([width, height]) {
        Ok([width, height]) => Ok(PixelSize { width, height }),
        Err(_) if width == 0 => Err(CaptureTomlError::InvalidWidth {
            key: "default_size.width",
        }),
        Err(_) => Err(CaptureTomlError::InvalidHeight {
            key: "default_size.height",
        }),
    }
}

/// Parses a `WIDTHxHEIGHT` pixel-size literal.
///
/// # Errors
///
/// Returns [`ParseSizeError`] when the value omits the separator, contains a
/// non-integer dimension, or uses a zero dimension.
pub fn parse_size(value: &str) -> Result<PixelSize, ParseSizeError> {
    let Some((width, height)) = value.split_once(['x', 'X']) else {
        return Err(ParseSizeError::MissingSeparator);
    };

    let width = width
        .parse::<u32>()
        .map_err(|_| ParseSizeError::InvalidWidth)?;
    let height = height
        .parse::<u32>()
        .map_err(|_| ParseSizeError::InvalidHeight)?;

    match <[NonZeroU32; 2]>::try_from([width, height]) {
        Ok([width, height]) => Ok(PixelSize { width, height }),
        Err(_) if width == 0 => Err(ParseSizeError::ZeroWidth),
        Err(_) => Err(ParseSizeError::ZeroHeight),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_root_default_size() {
        let config = CaptureToml::parse(
            r#"
                [default_size]
                width = 1600
                height = 900
            "#,
        )
        .unwrap();
        assert_eq!(config.default_size, PixelSize::new(1600, 900));
    }

    #[test]
    fn default_size_requires_named_dimensions() {
        assert_eq!(
            CaptureToml::parse("default_size = { height = 480, width = 640 }")
                .unwrap()
                .default_size,
            PixelSize::new(640, 480)
        );
        std::assert_matches!(
            CaptureToml::parse("default_size = [640, 480]"),
            Err(CaptureTomlError::InvalidSizeFormat {
                key: "default_size"
            })
        );
    }

    #[test]
    fn invalid_dimensions_keep_their_source_location() {
        let input = "[default_size]\nwidth = 4294967296\nheight = 480";
        let Err(CaptureTomlError::Toml(error)) = CaptureToml::parse(input) else {
            panic!("expected an out-of-range width error");
        };
        assert_eq!(&input[error.span().unwrap()], "4294967296");
    }

    #[test]
    fn rejects_missing_default_size() {
        assert!(matches!(
            CaptureToml::parse(""),
            Err(CaptureTomlError::MissingDefaultSize)
        ));
    }

    #[test]
    fn parses_size_with_uppercase_separator() {
        assert_eq!(parse_size("1600X900"), Ok(PixelSize::new(1600, 900)));
    }

    #[test]
    fn rejects_malformed_size() {
        assert_eq!(parse_size("1600"), Err(ParseSizeError::MissingSeparator));
        assert_eq!(parse_size("wide x 900"), Err(ParseSizeError::InvalidWidth));
        assert_eq!(parse_size("1600xhigh"), Err(ParseSizeError::InvalidHeight));
        assert_eq!(parse_size("0x900"), Err(ParseSizeError::ZeroWidth));
        assert_eq!(parse_size("1600x0"), Err(ParseSizeError::ZeroHeight));
        assert_eq!(parse_size("0x0"), Err(ParseSizeError::ZeroWidth));
    }

    #[test]
    fn first_separator_ends_the_width_regardless_of_case() {
        for value in ["640X480x2", "640x480X2"] {
            assert_eq!(
                parse_size(value),
                Err(ParseSizeError::InvalidHeight),
                "{value}"
            );
        }
    }

    #[test]
    fn rejects_missing_size_fields() {
        assert!(matches!(
            CaptureToml::parse(
                r#"
[default_size]
height = 720
"#
            ),
            Err(CaptureTomlError::InvalidWidth {
                key: "default_size.width"
            })
        ));
        assert!(matches!(
            CaptureToml::parse(
                r#"
[default_size]
width = 1280
"#
            ),
            Err(CaptureTomlError::InvalidHeight {
                key: "default_size.height"
            })
        ));
    }

    #[test]
    fn maps_zero_sizes_to_existing_toml_errors() {
        assert_eq!(PixelSize::try_new(0, 1), None);
        assert_eq!(PixelSize::try_new(1, 0), None);
        assert!(std::panic::catch_unwind(|| PixelSize::new(0, 1)).is_err());
        assert!(matches!(
            CaptureToml::parse(
                r#"
                    [default_size]
                    width = 0
                    height = 900
                "#
            ),
            Err(CaptureTomlError::InvalidWidth {
                key: "default_size.width"
            })
        ));
        assert!(matches!(
            CaptureToml::parse(
                r#"
                    [default_size]
                    width = 1600
                    height = 0
                "#
            ),
            Err(CaptureTomlError::InvalidHeight {
                key: "default_size.height"
            })
        ));
    }
}
