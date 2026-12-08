#[cfg(not(feature = "std"))]
use alloc::string::String;
use core::{error, fmt};

/// The BIP-0039 error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    /// Mnemonic only supports 12, 15, 18, 21, or 24 words.
    InvalidWordCount(usize),
    /// Entropy length must be 16, 20, 24, 28, or 32 bytes.
    InvalidEntropyLength(usize),
    /// Mnemonic contains an unknown word.
    UnknownWord(String),
    /// The mnemonic has an invalid checksum.
    InvalidChecksum,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidWordCount(count) => {
                write!(f, "invalid word count: {count} (expected 12, 15, 18, 21, or 24)")
            },
            Error::InvalidEntropyLength(len) => {
                write!(f, "invalid entropy length: {len} bytes (expected 16, 20, 24, 28, or 32)")
            },
            Error::UnknownWord(word) => write!(f, "unknown word: {word}"),
            Error::InvalidChecksum => f.write_str("invalid checksum"),
        }
    }
}

impl error::Error for Error {}
