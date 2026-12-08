//! Word count specification for BIP-0039 mnemonics.

use core::fmt;

use super::BITS_PER_BYTE;
use crate::error::Error;

/// Determines the number of words present in a [`Mnemonic`](crate::Mnemonic) phrase.
#[repr(u8)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WordCount {
    /// 12 words, entropy length: 128 bits, checksum length: 4 bits.
    #[default]
    Words12 = 12,
    /// 15 words, entropy length: 160 bits, checksum length: 5 bits.
    Words15 = 15,
    /// 18 words, entropy length: 192 bits, checksum length: 6 bits.
    Words18 = 18,
    /// 21 words, entropy length: 224 bits, checksum length: 7 bits.
    Words21 = 21,
    /// 24 words, entropy length: 256 bits, checksum length: 8 bits.
    Words24 = 24,
}

impl fmt::Display for WordCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} words (entropy {} bits + checksum {} bits)",
            self.as_usize(),
            self.entropy_bits(),
            self.checksum_bits()
        )
    }
}

impl From<WordCount> for usize {
    #[inline]
    fn from(count: WordCount) -> Self {
        count.as_usize()
    }
}

impl TryFrom<usize> for WordCount {
    type Error = Error;

    #[inline]
    fn try_from(count: usize) -> Result<Self, Self::Error> {
        Self::from_usize(count)
    }
}

impl WordCount {
    /// Returns the number of words.
    #[inline]
    pub const fn as_usize(self) -> usize {
        self as usize
    }

    /// Creates a [`WordCount`] for a mnemonic phrase with the given word count.
    #[inline]
    pub(crate) const fn from_usize(count: usize) -> Result<Self, Error> {
        Ok(match count {
            12 => Self::Words12,
            15 => Self::Words15,
            18 => Self::Words18,
            21 => Self::Words21,
            24 => Self::Words24,
            others => return Err(Error::InvalidWordCount(others)),
        })
    }

    /// Creates a [`WordCount`] for a mnemonic phrase with the given entropy byte length.
    #[inline]
    pub(crate) const fn from_entropy_bytes(len: usize) -> Result<Self, Error> {
        Ok(match len {
            16 => Self::Words12,
            20 => Self::Words15,
            24 => Self::Words18,
            28 => Self::Words21,
            32 => Self::Words24,
            others => return Err(Error::InvalidEntropyLength(others)),
        })
    }

    /// Returns the size of entropy in bytes.
    #[inline]
    pub(crate) const fn entropy_bytes(self) -> usize {
        match self {
            Self::Words12 => 16,
            Self::Words15 => 20,
            Self::Words18 => 24,
            Self::Words21 => 28,
            Self::Words24 => 32,
        }
    }

    /// Returns the size of entropy in bits.
    #[inline]
    pub(crate) const fn entropy_bits(self) -> usize {
        self.entropy_bytes() * BITS_PER_BYTE
    }

    /// Returns the size of checksum in bits.
    #[inline]
    pub(crate) const fn checksum_bits(self) -> usize {
        match self {
            Self::Words12 => 4,
            Self::Words15 => 5,
            Self::Words18 => 6,
            Self::Words21 => 7,
            Self::Words24 => 8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count_conversions_and_lengths() {
        let cases = [
            (WordCount::Words12, 12, 16, 128, 4),
            (WordCount::Words15, 15, 20, 160, 5),
            (WordCount::Words18, 18, 24, 192, 6),
            (WordCount::Words21, 21, 28, 224, 7),
            (WordCount::Words24, 24, 32, 256, 8),
        ];

        for (count, words, bytes, bits, cs) in cases {
            assert_eq!(usize::from(count), words);
            assert_eq!(WordCount::try_from(words), Ok(count));
            assert_eq!(WordCount::from_entropy_bytes(bytes), Ok(count));
            assert_eq!(count.as_usize(), words);
            assert_eq!(count.entropy_bytes(), bytes);
            assert_eq!(count.entropy_bits(), bits);
            assert_eq!(count.checksum_bits(), cs);
        }

        assert_eq!(WordCount::Words12.to_string(), "12 words (entropy 128 bits + checksum 4 bits)");
        assert_eq!(WordCount::try_from(0), Err(Error::InvalidWordCount(0)));
        assert_eq!(WordCount::try_from(13), Err(Error::InvalidWordCount(13)));
        assert_eq!(WordCount::from_entropy_bytes(15), Err(Error::InvalidEntropyLength(15)));
    }
}
