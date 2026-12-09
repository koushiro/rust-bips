use std::fmt;

use anyhow::{Result, anyhow, ensure};
use bip0039::{AnyMnemonic, BuiltInLanguage, WordCount};
use clap::{Args, ValueEnum, error::ErrorKind};
use serde::Serialize;
use zeroize::Zeroizing;

use crate::args::{Input, Language, Output, Passphrase};

#[derive(Args)]
pub struct Seed {
    #[command(flatten)]
    pub input: Input,

    /// Limit mnemonic validation to this wordlist (default: auto-detect).
    #[arg(short = 'l', long, value_enum)]
    pub lang: Option<Language>,

    #[command(flatten)]
    pub passphrase: Passphrase,

    #[command(flatten)]
    pub output: Output,
}

#[derive(Serialize)]
struct DerivedSeed<'a> {
    seed: &'a str,
}

impl fmt::Display for DerivedSeed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.seed)
    }
}

impl Seed {
    pub fn run(self) -> Result<()> {
        ensure!(
            !(self.input.uses_stdin() && self.passphrase.uses_stdin()),
            clap::Error::raw(
                ErrorKind::ArgumentConflict,
                "cannot read both mnemonic and passphrase from stdin",
            )
        );

        let input = self.input.read("Mnemonic: ")?;
        let value = input.trim();
        ensure!(!value.is_empty(), "input is empty; expected a mnemonic");

        let mnemonic = parse_mnemonic(value, self.lang)?;
        let passphrase = self.passphrase.read()?;
        let seed = Zeroizing::new(mnemonic.to_seed(passphrase.as_str()));
        let seed_hex = Zeroizing::new(const_hex::encode_prefixed(seed.as_ref()));

        self.output.write(&DerivedSeed { seed: &seed_hex })
    }
}

fn parse_mnemonic(value: &str, language: Option<Language>) -> Result<AnyMnemonic> {
    let words = value.split_whitespace().count();
    WordCount::try_from(words)
        .map_err(|_| anyhow!("mnemonic must contain 12, 15, 18, 21, or 24 words"))?;

    if let Some(language) = language {
        return AnyMnemonic::from_phrase(BuiltInLanguage::from(language), value).map_err(|error| {
            match error {
                bip0039::Error::InvalidChecksum => {
                    anyhow!(
                        "invalid mnemonic: checksum validation failed for the selected language"
                    )
                },
                bip0039::Error::UnknownWord(_) => {
                    anyhow!("invalid mnemonic: contains an unknown word for the selected language")
                },
                _ => anyhow!(
                    "invalid mnemonic: word or checksum validation failed for the selected language"
                ),
            }
        });
    }

    let mut saw_checksum_error = false;
    for &language in Language::value_variants() {
        match AnyMnemonic::from_phrase(BuiltInLanguage::from(language), value) {
            Ok(mnemonic) => return Ok(mnemonic),
            Err(bip0039::Error::InvalidChecksum) => saw_checksum_error = true,
            Err(_) => {},
        }
    }

    Err(anyhow!(if saw_checksum_error {
        "invalid mnemonic: checksum validation failed"
    } else {
        "invalid mnemonic: no built-in wordlist passed word and checksum validation"
    }))
}
