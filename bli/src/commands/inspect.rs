use std::fmt;

use anyhow::{Result, anyhow, ensure};
use bip0032::ChildNumber;
use bip0039::{AnyMnemonic, BuiltInLanguage, WordCount};
use clap::{Args, ValueEnum, error::ErrorKind};
use serde::Serialize;

use crate::{
    args::{Input, Language, Output},
    key::{Key, Network, version_info},
};

#[derive(Args)]
pub struct Inspect {
    #[command(flatten)]
    pub input: Input,

    /// Limit mnemonic validation to this wordlist (default: auto-detect).
    #[arg(short = 'l', long, value_enum)]
    pub lang: Option<Language>,

    #[command(flatten)]
    pub output: Output,
}

#[derive(Serialize)]
struct MnemonicInfo {
    #[serde(rename = "type")]
    kind: &'static str,
    words: usize,
    languages: Vec<Language>,
}

impl fmt::Display for MnemonicInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Valid mnemonic")?;
        writeln!(f, "words: {}", self.words)?;
        f.write_str("languages: ")?;
        for (index, language) in self.languages.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            f.write_str(language.name())?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct KeyInfo {
    #[serde(rename = "type")]
    kind: &'static str,
    key_type: &'static str,
    network: Option<Network>,
    version: Option<&'static str>,
    version_bytes: String,
    depth: u8,
    child_number: u32,
    parent_fingerprint: String,
}

impl fmt::Display for KeyInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Valid extended {} key", self.key_type)?;
        writeln!(f, "network: {}", self.network.map_or("unknown", Network::name))?;
        writeln!(f, "version: {} ({})", self.version.unwrap_or("unknown"), self.version_bytes)?;
        writeln!(f, "depth: {}", self.depth)?;
        let child = ChildNumber::from_bytes(self.child_number.to_be_bytes());
        writeln!(f, "child: {child}")?;
        write!(f, "parent fingerprint: {}", self.parent_fingerprint)
    }
}

impl Inspect {
    pub fn run(self) -> Result<()> {
        let input = self.input.read("Mnemonic or extended key: ")?;
        let value = input.trim();
        ensure!(!value.is_empty(), "input is empty; expected a mnemonic or extended key");

        // Mnemonics have whitespace-separated words; keys are a single Base58Check token.
        let word_count = value.split_whitespace().count();
        if word_count > 1 {
            let mnemonic_info = inspect_mnemonic(value, word_count, self.lang)?;
            return self.output.write(&mnemonic_info);
        }

        if let Some(language) = self.lang {
            // Preserve the usage error when `--lang` is explicitly combined with an extended key,
            // while reporting mnemonic validation errors for non-key single-token input.
            if Key::parse(value).is_ok() {
                return Err(clap::Error::raw(
                    ErrorKind::ArgumentConflict,
                    "--lang only applies to mnemonic input",
                )
                .into());
            }
            let mnemonic_info = inspect_mnemonic(value, word_count, Some(language))?;
            return self.output.write(&mnemonic_info);
        }

        let key_info = inspect_extended_key(value)?;
        self.output.write(&key_info)
    }
}

fn inspect_mnemonic(value: &str, words: usize, language: Option<Language>) -> Result<MnemonicInfo> {
    WordCount::try_from(words)
        .map_err(|_| anyhow!("mnemonic must contain 12, 15, 18, 21, or 24 words"))?;

    let languages = if let Some(language) = language {
        AnyMnemonic::validate(BuiltInLanguage::from(language), value).map_err(
            |error| match error {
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
            },
        )?;
        vec![language]
    } else {
        let mut matches = Vec::new();
        let mut saw_checksum_error = false;
        for &language in Language::value_variants() {
            match AnyMnemonic::validate(BuiltInLanguage::from(language), value) {
                Ok(()) => matches.push(language),
                Err(bip0039::Error::InvalidChecksum) => saw_checksum_error = true,
                Err(_) => {},
            }
        }
        ensure!(
            !matches.is_empty(),
            if saw_checksum_error {
                "invalid mnemonic: checksum validation failed"
            } else {
                "invalid mnemonic: no built-in wordlist passed word and checksum validation"
            }
        );
        matches
    };

    Ok(MnemonicInfo { kind: "mnemonic", words, languages })
}

fn inspect_extended_key(value: &str) -> Result<KeyInfo> {
    let key = Key::parse(value)?;

    let version = key.version();
    let known = version_info(version);

    Ok(KeyInfo {
        kind: "extended-key",
        key_type: if version.is_private() { "private" } else { "public" },
        network: known.as_ref().map(|info| info.network),
        version: known.as_ref().map(|info| info.name),
        version_bytes: version.to_string(),
        depth: key.depth(),
        child_number: key.child_number().into(),
        parent_fingerprint: const_hex::encode(key.parent_fingerprint()),
    })
}
