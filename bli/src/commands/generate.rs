use std::{fmt, path::PathBuf, result::Result as StdResult};

use anyhow::{Result, ensure};
use bip0039::{AnyMnemonic, BuiltInLanguage, WordCount};
use clap::Args;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::args::{
    Language, Output,
    input::{prompt, read_file},
};

#[derive(Args)]
pub struct Generate {
    /// Number of mnemonic words: 12, 15, 18, 21, or 24.
    #[arg(short = 'w', long, default_value = "12", value_parser = parse_words)]
    pub words: WordCount,

    /// Mnemonic wordlist language.
    #[arg(short = 'l', long, value_enum, default_value_t = Language::English)]
    pub lang: Language,

    #[command(flatten)]
    pub passphrase: Passphrase,

    #[command(flatten)]
    pub output: Output,
}

#[derive(Args)]
pub struct Passphrase {
    /// Prompt twice for a hidden BIP39 passphrase (default: empty passphrase).
    #[arg(long, conflicts_with = "passphrase_file")]
    pub passphrase_prompt: bool,

    /// Read the BIP39 passphrase from a UTF-8 file, or '-' for stdin.
    #[arg(long, value_name = "PATH")]
    pub passphrase_file: Option<PathBuf>,
}

impl Passphrase {
    pub fn read(&self) -> Result<Zeroizing<String>> {
        self.read_with(prompt)
    }

    fn read_with(
        &self,
        mut prompt_fn: impl FnMut(&str) -> Result<Zeroizing<String>>,
    ) -> Result<Zeroizing<String>> {
        if let Some(path) = &self.passphrase_file {
            return read_file(path);
        }
        if self.passphrase_prompt {
            let passphrase = prompt_fn("Passphrase: ")?;
            let confirmation = prompt_fn("Confirm passphrase: ")?;
            ensure!(passphrase == confirmation, "passphrases do not match");
            return Ok(passphrase);
        }
        Ok(Zeroizing::new(String::new()))
    }
}

fn parse_words(value: &str) -> StdResult<WordCount, String> {
    value
        .parse::<usize>()
        .ok()
        .and_then(|count| WordCount::try_from(count).ok())
        .ok_or_else(|| "word count must be 12, 15, 18, 21, or 24".to_owned())
}

#[derive(Serialize)]
struct Generated<'a> {
    mnemonic: &'a str,
    entropy: &'a str,
    seed: &'a str,
    passphrase: &'a str,
    language: Language,
    words: usize,
}

impl fmt::Display for Generated<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "mnemonic: {}", self.mnemonic)?;
        writeln!(f, "entropy: {}", self.entropy)?;
        writeln!(f, "seed: {}", self.seed)?;
        writeln!(f, "language: {}", self.language.name())?;
        write!(f, "words: {}", self.words)
    }
}

impl Generate {
    pub fn run(self) -> Result<()> {
        let passphrase = self.passphrase.read()?;
        let mnemonic = AnyMnemonic::generate(BuiltInLanguage::from(self.lang), self.words);
        let seed = Zeroizing::new(mnemonic.to_seed(passphrase.as_str()));
        let entropy_hex = Zeroizing::new(const_hex::encode_prefixed(mnemonic.entropy()));
        let seed_hex = Zeroizing::new(const_hex::encode_prefixed(seed.as_ref()));

        self.output.write(&Generated {
            mnemonic: mnemonic.phrase(),
            entropy: &entropy_hex,
            seed: &seed_hex,
            passphrase: &passphrase,
            language: self.lang,
            words: self.words.as_usize(),
        })
    }
}

#[cfg(test)]
mod tests {
    use zeroize::Zeroizing;

    use super::Passphrase;

    #[test]
    fn passphrase_prompt_checks_confirmation_match() {
        let prompt = Passphrase { passphrase_prompt: true, passphrase_file: None };

        let mut matching = ["secret", "secret"].into_iter();
        let value = prompt
            .read_with(|_| Ok(Zeroizing::new(matching.next().unwrap().to_owned())))
            .expect("matching passphrases should succeed");
        assert_eq!(value.as_str(), "secret");

        let mut mismatched = ["secret", "different"].into_iter();
        let err = prompt
            .read_with(|_| Ok(Zeroizing::new(mismatched.next().unwrap().to_owned())))
            .expect_err("mismatched passphrases should fail");
        assert!(err.to_string().contains("passphrases do not match"));
    }

    #[test]
    fn passphrase_defaults_to_empty_without_prompt() {
        let default = Passphrase { passphrase_prompt: false, passphrase_file: None };
        let value = default
            .read_with(|_| unreachable!("should not prompt by default"))
            .expect("default passphrase should succeed");
        assert!(value.is_empty());
    }
}
