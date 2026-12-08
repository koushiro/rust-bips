//! Supported languages for BIP-0039.
//!
//! This module is the public surface for language support.
//!
//! - [`Language`] is the compile-time capability trait implemented by wordlists.
//! - [`AnyLanguage`] provides a lightweight runtime handle to any [`Language`] implementation.
//! - [`BuiltInLanguage`] enumerates the built-in languages enabled in this build.
//! - Built-in language marker types (e.g. [`English`]) are enabled via Cargo features and backed
//!   by crate-private generated wordlists.

use core::{
    any::{self, TypeId},
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ptr,
};

mod builtin;
pub use self::builtin::*;

/// Language to be used for the mnemonic phrase.
///
/// Consumers may implement this trait for their own language types by providing:
/// - [`Language::words`]
/// - [`Language::word_of`]
/// - [`Language::index_of`]
///
/// # Requirements
/// - `words()` must return the full underlying word list for this language (2048 words) in BIP-0039
///   order, not just a view of a specific mnemonic, and must be NFKD-normalized and unique.
/// - `word_of(index)` must return a valid word for all indices `[0..2048)`.
/// - `index_of(word)` must return the correct index (BIP-0039 order) for all words in the language
///   wordlist; return `None` for unknown words.
pub trait Language: Sized + 'static {
    /// Returns the full BIP-0039 word list for this language (2048 words) in BIP-0039 order.
    fn words() -> &'static [&'static str; 2048];

    /// Returns the word at `index` (BIP-0039 order).
    ///
    /// # Panics
    /// Panics if `index >= 2048`.
    fn word_of(index: usize) -> &'static str {
        Self::words()[index]
    }

    /// Returns the index of `word` in the word list (BIP-0039 order).
    fn index_of(word: &str) -> Option<usize>;
}

struct LanguageVTable {
    words: fn() -> &'static [&'static str; 2048],
    word_of: fn(usize) -> &'static str,
    index_of: fn(&str) -> Option<usize>,
    type_id: fn() -> TypeId,
    type_name: fn() -> &'static str,
}

/// A runtime handle to a [`Language`] implementation.
///
/// `Mnemonic<L>` selects the language at compile-time via a type parameter, which is great for
/// monomorphization and `no_std` environments, but can be awkward when you want to select a
/// language at runtime (e.g. from user configuration).
///
/// `AnyLanguage` is a lightweight, pointer-sized `Copy` handle backed by a static vtable that
/// allows selecting a language at runtime without changing the existing `Language` trait or the
/// generic `Mnemonic` API.
#[derive(Clone, Copy)]
pub struct AnyLanguage {
    vtable: &'static LanguageVTable,
}

impl Default for AnyLanguage {
    #[inline]
    fn default() -> Self {
        Self::of::<English>()
    }
}

impl fmt::Debug for AnyLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("AnyLanguage").field(&(self.vtable.type_name)()).finish()
    }
}

impl PartialEq for AnyLanguage {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self.vtable, other.vtable) || (self.vtable.type_id)() == (other.vtable.type_id)()
    }
}

impl Eq for AnyLanguage {}

impl Hash for AnyLanguage {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.vtable.type_id)().hash(state);
    }
}

impl From<BuiltInLanguage> for AnyLanguage {
    #[inline]
    fn from(value: BuiltInLanguage) -> Self {
        Self::from_builtin(value)
    }
}

impl AnyLanguage {
    /// Creates an [`AnyLanguage`] from a [`Language`] implementation.
    #[inline]
    pub const fn of<L: Language>() -> Self {
        Self {
            vtable: const {
                &LanguageVTable {
                    words: L::words,
                    word_of: L::word_of,
                    index_of: L::index_of,
                    type_id: TypeId::of::<L>,
                    type_name: any::type_name::<L>,
                }
            },
        }
    }

    /// Creates an [`AnyLanguage`] from a [`BuiltInLanguage`].
    #[inline]
    pub const fn from_builtin(language: BuiltInLanguage) -> Self {
        builtin::to_any_language(language)
    }

    /// Returns the full BIP-0039 word list for this language (2048 words) in BIP-0039 order.
    #[inline]
    pub fn words(self) -> &'static [&'static str; 2048] {
        (self.vtable.words)()
    }

    /// Returns the word at `index` (BIP-0039 order).
    ///
    /// # Panics
    /// Panics if `index >= 2048`.
    #[inline]
    pub fn word_of(self, index: usize) -> &'static str {
        (self.vtable.word_of)(index)
    }

    /// Returns the index of `word` in the word list (BIP-0039 order).
    #[inline]
    pub fn index_of(self, word: &str) -> Option<usize> {
        (self.vtable.index_of)(word)
    }
}

/// Crate-internal lookup abstraction that preserves static dispatch for [`Language`] types
/// while also supporting runtime-selected [`AnyLanguage`].
pub(crate) trait WordLookup: Copy {
    fn word_of(self, index: usize) -> &'static str;
    fn index_of(self, word: &str) -> Option<usize>;
}

/// Zero-sized [`WordLookup`] adapter for compile-time [`Language`] types.
#[derive(PartialEq, Eq)]
pub(crate) struct StaticLanguage<L>(PhantomData<L>);

impl<L> Copy for StaticLanguage<L> {}

impl<L> Clone for StaticLanguage<L> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<L> StaticLanguage<L> {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<L: Language> WordLookup for StaticLanguage<L> {
    #[inline]
    fn word_of(self, index: usize) -> &'static str {
        L::word_of(index)
    }

    #[inline]
    fn index_of(self, word: &str) -> Option<usize> {
        L::index_of(word)
    }
}

impl WordLookup for AnyLanguage {
    #[inline]
    fn word_of(self, index: usize) -> &'static str {
        AnyLanguage::word_of(self, index)
    }

    #[inline]
    fn index_of(self, word: &str) -> Option<usize> {
        AnyLanguage::index_of(self, word)
    }
}

#[cfg(test)]
mod tests {
    use core::mem;
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_any_language_layout_eq() {
        assert_eq!(mem::size_of::<AnyLanguage>(), mem::size_of::<usize>());
        assert_eq!(AnyLanguage::default(), AnyLanguage::of::<English>());

        let english = AnyLanguage::of::<English>();

        struct CustomLanguage;
        impl Language for CustomLanguage {
            fn words() -> &'static [&'static str; 2048] {
                English::words()
            }

            fn index_of(word: &str) -> Option<usize> {
                English::index_of(word)
            }
        }

        // Distinct types are never equal even when forwarding every method to `English`.
        let custom = AnyLanguage::of::<CustomLanguage>();
        assert_ne!(custom, english);

        // Same `TypeId` across distinct vtable addresses must still be equal and hash identically.
        static DUP_ENGLISH_VTABLE: LanguageVTable = LanguageVTable {
            words: English::words,
            word_of: English::word_of,
            index_of: English::index_of,
            type_id: TypeId::of::<English>,
            type_name: || "dup",
        };
        let dup_english = AnyLanguage { vtable: &DUP_ENGLISH_VTABLE };
        assert!(!ptr::eq(english.vtable, dup_english.vtable));
        assert_eq!(english, dup_english);

        let mut set = HashSet::new();
        assert!(set.insert(english));
        assert!(!set.insert(dup_english));
        assert!(set.insert(custom));
        assert_eq!(set.len(), 2);
    }
}
