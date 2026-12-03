//! Built-in BIP-0039 languages and generated wordlist bindings.
//!
//! The build script generates per-language wordlist files into `OUT_DIR`.
//! Each generated file defines:
//! - `WORDS`: `&'static str` array in BIP-0039 order (index -> word)
//! - `INDEX`: `phf::Map<&'static str, u16>` (word -> index)

use super::{AnyLanguage, Language};

/// Single source of truth for all built-in BIP-0039 languages.
///
/// Invokes `$callback!` with the full built-in language table so `BuiltInLanguage`,
/// marker structs, generated wordlist `include!`s, and unit tests stay in sync.
///
/// Checksums follow the official BIP-0039 wordlists specification:
/// <https://github.com/bitcoin/bips/blob/master/bip-0039/bip-0039-wordlists.md>
macro_rules! for_each_builtin_language {
    ($callback:ident) => {
        $callback! {
            {
                name: English,
                mod_name: english,
                doc: "The `English` language (always available).",
                sha256: "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda",
            },
            {
                feature: "chinese-simplified",
                name: ChineseSimplified,
                mod_name: chinese_simplified,
                doc: "The `Simplified Chinese` language.",
                sha256: "5c5942792bd8340cb8b27cd592f1015edf56a8c5b26276ee18a482428e7c5726",
            },
            {
                feature: "chinese-traditional",
                name: ChineseTraditional,
                mod_name: chinese_traditional,
                doc: "The `Traditional Chinese` language.",
                sha256: "417b26b3d8500a4ae3d59717d7011952db6fc2fb84b807f3f94ac734e89c1b5f",
            },
            {
                feature: "czech",
                name: Czech,
                mod_name: czech,
                doc: "The `Czech` language.",
                sha256: "7e80e161c3e93d9554c2efb78d4e3cebf8fc727e9c52e03b83b94406bdcc95fc",
            },
            {
                feature: "french",
                name: French,
                mod_name: french,
                doc: "The `French` language.",
                sha256: "ebc3959ab7801a1df6bac4fa7d970652f1df76b683cd2f4003c941c63d517e59",
            },
            {
                feature: "italian",
                name: Italian,
                mod_name: italian,
                doc: "The `Italian` language.",
                sha256: "d392c49fdb700a24cd1fceb237c1f65dcc128f6b34a8aacb58b59384b5c648c2",
            },
            {
                feature: "japanese",
                name: Japanese,
                mod_name: japanese,
                doc: "The `Japanese` language.",
                sha256: "2eed0aef492291e061633d7ad8117f1a2b03eb80a29d0e4e3117ac2528d05ffd",
            },
            {
                feature: "korean",
                name: Korean,
                mod_name: korean,
                doc: "The `Korean` language.",
                sha256: "9e95f86c167de88f450f0aaf89e87f6624a57f973c67b516e338e8e8b8897f60",
            },
            {
                feature: "portuguese",
                name: Portuguese,
                mod_name: portuguese,
                doc: "The `Portuguese` language.",
                sha256: "2685e9c194c82ae67e10ba59d9ea5345a23dc093e92276fc5361f6667d79cd3f",
            },
            {
                feature: "spanish",
                name: Spanish,
                mod_name: spanish,
                doc: "The `Spanish` language.",
                sha256: "46846a5a0139d1e3cb77293e521c2865f7bcdb82c44e8d0a06a2cd0ecba48c0b",
            },
        }
    };
}

macro_rules! include_wordlists {
    ($(
        {
            $(feature: $feature:literal,)?
            name: $name:ident,
            mod_name: $mod_name:ident,
            doc: $doc:literal,
            sha256: $sha256:literal,
        },
    )*) => {
        /// Per-language BIP-0039 wordlists generated at build time into `OUT_DIR`.
        mod wordlists {
            $(
                $(#[cfg(feature = $feature)])?
                pub(super) mod $mod_name {
                    include!(concat!(
                        env!("OUT_DIR"),
                        "/bip0039_wordlist_",
                        stringify!($mod_name),
                        ".rs"
                    ));
                }
            )*
        }
    };
}

for_each_builtin_language!(include_wordlists);

macro_rules! define_builtin_languages {
    ($(
        {
            $(feature: $feature:literal,)?
            name: $name:ident,
            mod_name: $mod_name:ident,
            doc: $doc:literal,
            sha256: $sha256:literal,
        },
    )*) => {
        /// Built-in BIP-0039 languages enabled in this build.
        ///
        /// Variants are gated by Cargo features (`English` is always available).
        #[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Hash)]
        #[non_exhaustive]
        pub enum BuiltInLanguage {
            $(
                #[doc = $doc]
                $(#[cfg(feature = $feature)])?
                $(#[cfg_attr(docsrs, doc(cfg(feature = $feature)))])?
                $name,
            )*
        }

        impl Default for BuiltInLanguage {
            #[inline]
            fn default() -> Self {
                Self::English
            }
        }

        impl BuiltInLanguage {
            /// Returns all built-in languages enabled in this build.
            #[inline]
            pub const fn all() -> &'static [Self] {
                &[
                    $(
                        $(#[cfg(feature = $feature)])?
                        Self::$name,
                    )*
                ]
            }
        }

        #[inline]
        pub(super) const fn to_any_language(language: BuiltInLanguage) -> AnyLanguage {
            match language {
                $(
                    $(#[cfg(feature = $feature)])?
                    BuiltInLanguage::$name => AnyLanguage::of::<$name>(),
                )*
            }
        }

        $(
            #[doc = $doc]
            $(#[cfg(feature = $feature)])?
            $(#[cfg_attr(docsrs, doc(cfg(feature = $feature)))])?
            #[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq, Hash)]
            pub struct $name;

            $(#[cfg(feature = $feature)])?
            impl Language for $name {
                #[inline]
                fn words() -> &'static [&'static str; 2048] {
                    Self::words()
                }

                #[inline]
                fn index_of(word: &str) -> Option<usize> {
                    wordlists::$mod_name::INDEX.get(word).copied().map(|i| i as usize)
                }
            }

            $(#[cfg(feature = $feature)])?
            impl $name {
                #[doc = concat!(
                    "Returns the full BIP-0039 `",
                    stringify!($name),
                    "` word list (2048 words) in BIP-0039 order."
                )]
                #[inline]
                pub const fn words() -> &'static [&'static str; 2048] {
                    &wordlists::$mod_name::WORDS
                }
            }
        )*
    };
}

for_each_builtin_language!(define_builtin_languages);

#[cfg(test)]
mod tests {
    use super::*;

    fn calculate_checksum(name: &str, words: &[&'static str; 2048]) -> String {
        use sha2::{Digest, Sha256};

        let mut digest = Sha256::new();

        for (i, &word) in words.iter().enumerate() {
            assert!(
                unicode_normalization::is_nfkd(word),
                "word list '{name}' is not NFKD normalized at index {i}",
            );
            digest.update(word.as_bytes());
            digest.update(b"\n");
        }

        const_hex::encode(digest.finalize())
    }

    #[test]
    fn validate_wordlist_checksums() {
        struct Case {
            name: &'static str,
            expected_hex_checksum: &'static str,
            words: fn() -> &'static [&'static str; 2048],
            lang: AnyLanguage,
        }

        macro_rules! collect_cases {
            ($(
                {
                    $(feature: $feature:literal,)?
                    name: $name:ident,
                    mod_name: $mod_name:ident,
                    doc: $doc:literal,
                    sha256: $sha256:literal,
                },
            )*) => {{
                let mut cases: Vec<Case> = Vec::new();
                $(
                    $(#[cfg(feature = $feature)])?
                    cases.push(Case {
                        name: stringify!($mod_name),
                        expected_hex_checksum: $sha256,
                        words: $name::words,
                        lang: AnyLanguage::of::<$name>(),
                    });
                )*
                cases
            }};
        }

        let cases = for_each_builtin_language!(collect_cases);
        assert_eq!(cases.len(), BuiltInLanguage::all().len());

        for case in cases {
            let words = (case.words)();
            assert_eq!(words.len(), 2048);
            assert!(core::ptr::eq(case.lang.words(), words));

            let got_hex_checksum = calculate_checksum(case.name, words);

            for (i, &word) in words.iter().enumerate() {
                assert_eq!(case.lang.word_of(i), word);
                assert_eq!(case.lang.index_of(word), Some(i));
            }

            assert_eq!(
                got_hex_checksum, case.expected_hex_checksum,
                "checksum mismatch for language '{}'",
                case.name
            );
        }
    }

    #[test]
    fn test_builtin_language_match() {
        macro_rules! assert_all_builtins {
            ($(
                {
                    $(feature: $feature:literal,)?
                    name: $name:ident,
                    mod_name: $mod_name:ident,
                    doc: $doc:literal,
                    sha256: $sha256:literal,
                },
            )*) => {{
                $(
                    $(#[cfg(feature = $feature)])?
                    {
                        let builtin = BuiltInLanguage::$name;
                        let from_builtin = AnyLanguage::from_builtin(builtin);
                        let from_type = AnyLanguage::of::<$name>();
                        assert_eq!(from_builtin, from_type);
                        assert_eq!(AnyLanguage::from(builtin), from_type);
                    }
                )*
            }};
        }

        for_each_builtin_language!(assert_all_builtins);
        assert_eq!(BuiltInLanguage::default(), BuiltInLanguage::English);
        assert!(BuiltInLanguage::all().contains(&BuiltInLanguage::English));
    }
}
