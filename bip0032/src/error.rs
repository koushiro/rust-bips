//! Error types for bip0032 operations.

#[cfg(not(feature = "std"))]
use alloc::{
    borrow::Cow,
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};
use core::{error, fmt};
#[cfg(feature = "std")]
use std::borrow::Cow;

/// Result type for bip0032 operations.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// The boxed, thread-safe source error type.
pub type ErrorSource = Box<dyn error::Error + Send + Sync + 'static>;

/// Error categories for bip0032 operations.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ErrorKind {
    /// Invalid seed input.
    InvalidSeed,
    /// Invalid derivation path input.
    InvalidPath,
    /// Invalid extended key payload input.
    InvalidPayload,
    /// Invalid extended key version usage.
    InvalidVersion,
    /// Invalid key material or encoding.
    InvalidKeyData,
    /// Invalid key derivation request or result.
    InvalidDerivation,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::InvalidSeed => f.write_str("InvalidSeed"),
            ErrorKind::InvalidPath => f.write_str("InvalidPath"),
            ErrorKind::InvalidPayload => f.write_str("InvalidPayload"),
            ErrorKind::InvalidVersion => f.write_str("InvalidVersion"),
            ErrorKind::InvalidKeyData => f.write_str("InvalidKeyData"),
            ErrorKind::InvalidDerivation => f.write_str("InvalidDerivation"),
        }
    }
}

/// Error type for bip0032 operations.
pub struct Error(Box<ErrorInner>);

struct ErrorInner {
    kind: ErrorKind,
    message: Cow<'static, str>,
    context: Vec<(&'static str, String)>,
    source: Option<ErrorSource>,
}

impl Error {
    /// Creates a new error with the given kind and message.
    pub(crate) fn new(kind: ErrorKind, message: impl Into<Cow<'static, str>>) -> Self {
        Self(Box::new(ErrorInner {
            kind,
            message: message.into(),
            context: Vec::new(),
            source: None,
        }))
    }

    /// Returns the error kind.
    pub const fn kind(&self) -> ErrorKind {
        self.0.kind
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.0.message
    }

    /// Returns the error context entries.
    pub fn context(&self) -> &[(&'static str, String)] {
        &self.0.context
    }

    /// Adds a context entry to the error.
    pub(crate) fn with_context(mut self, key: &'static str, value: impl ToString) -> Self {
        self.0.context.push((key, value.to_string()));
        self
    }

    /// Attaches a source error.
    pub(crate) fn set_source(mut self, source: impl Into<ErrorSource>) -> Self {
        debug_assert!(self.0.source.is_none(), "source already set");
        self.0.source = Some(source.into());
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.0.kind, self.0.message)?;

        if !self.0.context.is_empty() {
            f.write_str(" { ")?;
            for (index, (key, value)) in self.0.context.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{key}={value}")?;
            }
            f.write_str(" }")?;
        }

        Ok(())
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}: {}", self.0.kind, self.0.message)?;
        if !self.0.context.is_empty() {
            writeln!(f, "Context:")?;
            for (key, value) in &self.0.context {
                writeln!(f, "    {key}: {value}")?;
            }
        }
        if let Some(source) = &self.0.source {
            writeln!(f, "Source: {source}")?;
        }
        Ok(())
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        self.0.source.as_deref().map(|err| err as &(dyn error::Error + 'static))
    }
}
