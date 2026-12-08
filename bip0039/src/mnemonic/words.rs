//! Fixed-capacity stack buffer for BIP-0039 mnemonic words.
//!
//! Both entropy encoding (`entropy.rs`) and phrase decoding (`phrase.rs`) collect up to
//! [`MAX_WORD_COUNT`] word slices on the stack while tracking their total UTF-8 byte length so
//! that joining them into a normalized single-space phrase allocates the exact capacity in one
//! shot.

#[cfg(not(feature = "std"))]
use alloc::string::String;

use zeroize::Zeroizing;

use super::MAX_WORD_COUNT;

/// Fixed-capacity stack buffer holding up to [`MAX_WORD_COUNT`] mnemonic word slices.
pub struct Words<'a> {
    words: [&'a str; MAX_WORD_COUNT],
    len: usize,
    total_bytes: usize,
}

impl<'a> Words<'a> {
    /// Creates an empty word buffer.
    #[inline]
    pub const fn new() -> Self {
        Self { words: [""; MAX_WORD_COUNT], len: 0, total_bytes: 0 }
    }

    /// Appends a word slice to the buffer.
    ///
    /// # Panics
    /// Panics if the buffer already contains [`MAX_WORD_COUNT`] words.
    #[inline]
    pub fn push(&mut self, word: &'a str) {
        debug_assert!(self.len < MAX_WORD_COUNT, "word buffer overflow");
        self.words[self.len] = word;
        self.len += 1;
        self.total_bytes += word.len();
    }

    /// Returns the number of collected words.
    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns the collected words as a slice.
    #[inline]
    pub fn as_slice(&self) -> &[&'a str] {
        &self.words[..self.len]
    }

    /// Joins the collected words with single ASCII spaces using exact pre-allocated capacity.
    pub fn join(&self) -> Zeroizing<String> {
        let words = self.as_slice();
        if words.is_empty() {
            return Zeroizing::new(String::new());
        }

        let exact_len = self.total_bytes + (words.len() - 1);
        let mut out = String::with_capacity(exact_len);
        out.push_str(words[0]);
        for &word in &words[1..] {
            out.push(' ');
            out.push_str(word);
        }
        Zeroizing::new(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_words_push_and_exact_join() {
        let mut words = Words::new();
        assert_eq!(words.len(), 0);
        assert_eq!(words.join().as_str(), "");

        words.push("abandon");
        words.push("ability");
        words.push("able");

        assert_eq!(words.len(), 3);
        assert_eq!(words.as_slice(), &["abandon", "ability", "able"]);

        let joined = words.join();
        assert_eq!(joined.as_str(), "abandon ability able");
        assert_eq!(joined.capacity(), joined.len());
    }
}
