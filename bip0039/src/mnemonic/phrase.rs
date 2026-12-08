//! Phrase normalization and decoding internals.
//!
//! This module contains the logic to normalize and decode a BIP-0039 mnemonic phrase into:
//! - the original entropy bytes (stored inline in [`Entropy`])
//! - (optionally) a normalized phrase representation (single ASCII spaces)
//!
//! It is intentionally crate-private and designed to be the single source of truth
//! for decoding/validation logic used by `Mnemonic::from_phrase`, `Mnemonic::validate`,
//! and their `AnyMnemonic` counterparts.

#[cfg(not(feature = "std"))]
use alloc::string::{String, ToString};

use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfkd_quick};
use zeroize::Zeroizing;

use super::{
    BITS_PER_BYTE, BITS_PER_WORD, BitAccumulator, MAX_WORD_COUNT, WordCount, Words,
    entropy::{Entropy, MAX_ENTROPY_BYTES},
};
use crate::{error::Error, language::WordLookup};

/// Zeroizing owned representation of a BIP-0039 mnemonic phrase.
pub type Phrase = Zeroizing<String>;

/// Normalizes `phrase` to UTF-8 NFKD only when needed.
///
/// Returns `None` without allocating if `phrase` is pure ASCII or already passes `is_nfkd_quick`.
/// Otherwise returns an NFKD-normalized [`Phrase`] so the temporary buffer is wiped on drop.
#[inline]
pub fn normalize_utf8(phrase: &str) -> Option<Phrase> {
    if phrase.is_ascii() || is_nfkd_quick(phrase.chars()) == IsNormalized::Yes {
        None
    } else {
        Some(Phrase::new(phrase.nfkd().collect()))
    }
}

/// Controls whether decoding also constructs a normalized phrase (single ASCII spaces).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DecodeMode {
    /// Only validate / decode entropy. Do not allocate a normalized phrase.
    ValidateOnly,
    /// Also build a normalized phrase (single ASCII spaces).
    BuildNormalizedPhrase,
}

/// Internal decoded result used by `Mnemonic` and `AnyMnemonic`.
pub struct DecodedPhrase {
    pub(crate) entropy: Entropy,
    pub(crate) normalized_phrase: Option<Phrase>,
}

/// Decode a phrase into entropy and (optionally) a normalized phrase using any [`WordLookup`].
///
/// Note:
/// - This function assumes the input has already been normalized to UTF-8 NFKD by the caller.
pub fn decode_phrase(
    language: impl WordLookup,
    phrase: &str,
    mode: DecodeMode,
) -> Result<DecodedPhrase, Error> {
    let (words, count) = split_words(phrase)?;
    let entropy_bytes_len = count.entropy_bytes();
    let checksum_bits = count.checksum_bits();

    let mut entropy_bytes = Zeroizing::new([0u8; MAX_ENTROPY_BYTES]);
    let mut entropy_out = 0usize;
    let mut accumulator = BitAccumulator::new();

    for &word in words.as_slice() {
        let index = match language.index_of(word) {
            Some(i) => i as u64,
            None => return Err(Error::UnknownWord(word.to_string())),
        };

        accumulator.push_bits(index, BITS_PER_WORD);

        // Drain full bytes into entropy until entropy is complete.
        while entropy_out < entropy_bytes_len && accumulator.can_take(BITS_PER_BYTE) {
            entropy_bytes[entropy_out] = accumulator.take_bits(BITS_PER_BYTE) as u8;
            entropy_out += 1;
        }
    }

    debug_assert_eq!(entropy_out, entropy_bytes_len, "decoded entropy length mismatch (bytes)");
    debug_assert_eq!(accumulator.bits(), checksum_bits, "decoded checksum length mismatch (bits)");

    let entropy = Entropy::new(entropy_bytes, count);
    let actual_checksum = accumulator.take_bits(checksum_bits) as u8;

    // Verify checksum before allocating any normalized output string.
    if actual_checksum != entropy.checksum() {
        return Err(Error::InvalidChecksum);
    }

    let normalized_phrase = match mode {
        DecodeMode::ValidateOnly => None,
        DecodeMode::BuildNormalizedPhrase => Some(words.join()),
    };

    Ok(DecodedPhrase { entropy, normalized_phrase })
}

/// Single pass over whitespace-delimited words: collects up to 24 slices on the stack and
/// continues counting if there are more so `InvalidWordCount` reports the exact word count.
fn split_words(phrase: &str) -> Result<(Words<'_>, WordCount), Error> {
    let mut words = Words::new();
    let mut word_count = 0usize;

    for word in phrase.split_whitespace() {
        if word_count < MAX_WORD_COUNT {
            words.push(word);
        }
        word_count += 1;
    }

    let count = WordCount::from_usize(word_count)?;
    Ok((words, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::{English, StaticLanguage};

    #[test]
    fn test_normalize_utf8_fast_paths() {
        // Pure ASCII skips allocation.
        assert!(normalize_utf8("bottom drive obey").is_none());

        // Already-NFKD non-ASCII skips allocation.
        assert!(normalize_utf8("cafe\u{0301}").is_none());

        // Non-NFKD allocates an NFKD string.
        let normalized = normalize_utf8("café\u{3000}test").unwrap();
        assert_eq!(normalized.as_str(), "cafe\u{0301} test");
    }

    #[test]
    fn test_whitespace_normalization_and_exact_capacity() {
        let canonical = "bottom drive obey lake curtain smoke basket hold race lonely fit walk";
        let expected_entropy = const_hex::decode("1a486a5fbe53639984cb64b070755f7b").unwrap();
        let lang = StaticLanguage::<English>::new();

        for input in [
            canonical.to_string(),
            format!("  {canonical}  "),
            canonical.replace(' ', "   "),
            canonical.replace(' ', "\t"),
            canonical.replace(' ', "\n"),
            canonical.replace(' ', "\u{3000}"),
        ] {
            let normalized_in = normalize_utf8(&input);
            let phrase = normalized_in.as_deref().map_or(input.as_str(), String::as_str);
            let decoded = decode_phrase(lang, phrase, DecodeMode::BuildNormalizedPhrase).unwrap();
            let normalized = decoded.normalized_phrase.unwrap();
            assert_eq!(normalized.as_str(), canonical);
            assert_eq!(normalized.capacity(), normalized.len());
            assert_eq!(decoded.entropy.as_slice(), expected_entropy.as_slice());
        }
    }

    #[test]
    fn test_validate_only_skips_phrase_allocation() {
        let canonical = "bottom drive obey lake curtain smoke basket hold race lonely fit walk";
        let lang = StaticLanguage::<English>::new();

        let decoded = decode_phrase(lang, canonical, DecodeMode::ValidateOnly).unwrap();
        assert!(decoded.normalized_phrase.is_none());
    }

    #[test]
    fn test_word_count_error_priority_and_invalid_inputs() {
        let lang = StaticLanguage::<English>::new();

        // 25+ words (exceeding MAX_WORD_COUNT) with unknown words must report exact InvalidWordCount.
        for (words, expected) in [
            (vec![], Error::InvalidWordCount(0)),
            (vec!["notaword"; 11], Error::InvalidWordCount(11)),
            (vec!["notaword"; 25], Error::InvalidWordCount(25)),
            (vec!["abandon"; 30], Error::InvalidWordCount(30)),
        ] {
            let phrase = words.join(" ");
            assert_eq!(
                decode_phrase(lang, &phrase, DecodeMode::ValidateOnly).err(),
                Some(expected),
            );
        }

        // Unknown word with valid word count.
        let bad_word = "bottom drive obey lake curtain smoke basket hold race lonely fit shit";
        assert_eq!(
            decode_phrase(lang, bad_word, DecodeMode::ValidateOnly).err(),
            Some(Error::UnknownWord("shit".into())),
        );

        // Invalid checksum with valid word count and valid words.
        let bad_checksum =
            "bottom drive obey lake curtain smoke basket hold race lonely fit abandon";
        assert_eq!(
            decode_phrase(lang, bad_checksum, DecodeMode::ValidateOnly).err(),
            Some(Error::InvalidChecksum),
        );
    }

    #[cfg(feature = "japanese")]
    #[test]
    fn test_japanese_nfkd_and_ideographic_space() {
        use crate::language::Japanese;

        let phrase = "そつう\u{3000}れきだい\u{3000}ほんやく\u{3000}わかす\u{3000}りくつ\u{3000}ばいか\u{3000}ろせん\u{3000}やちん\u{3000}そつう\u{3000}れきだい\u{3000}ほんやく\u{3000}わかめ";
        let normalized_in = normalize_utf8(phrase);
        let input = normalized_in.as_deref().map_or(phrase, String::as_str);

        let decoded = decode_phrase(
            StaticLanguage::<Japanese>::new(),
            input,
            DecodeMode::BuildNormalizedPhrase,
        )
        .unwrap();
        let normalized = decoded.normalized_phrase.unwrap();
        assert_eq!(normalized.as_str(), phrase.nfkd().collect::<String>());
        assert_eq!(normalized.capacity(), normalized.len());
    }
}
