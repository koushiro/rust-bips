//! Curve-related error helpers.

#[cfg(not(feature = "std"))]
use alloc::string::{String, ToString};
use core::{error, fmt};

use crate::error::ErrorSource;

/// Common curve error type.
pub struct CurveError(ErrorSource);

impl CurveError {
    /// Creates a curve error from a source error.
    #[cfg(feature = "std")]
    pub fn new(error: impl Into<ErrorSource>) -> Self {
        Self(error.into())
    }

    /// Creates a curve error from a displayable error value.
    #[cfg(not(feature = "std"))]
    pub fn new(error: impl fmt::Display) -> Self {
        Self(ErrorSource::from(error.to_string()))
    }
}

impl fmt::Debug for CurveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl fmt::Display for CurveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl From<String> for CurveError {
    fn from(message: String) -> Self {
        Self(ErrorSource::from(message))
    }
}

impl From<&'static str> for CurveError {
    fn from(message: &'static str) -> Self {
        Self(ErrorSource::from(message))
    }
}

impl error::Error for CurveError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(self.0.as_ref())
    }
}
