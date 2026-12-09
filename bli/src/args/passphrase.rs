use std::path::{Path, PathBuf};

use anyhow::{Result, ensure};
use clap::Args;
use zeroize::Zeroizing;

use crate::args::input::{prompt, read_file};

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
    pub fn uses_stdin(&self) -> bool {
        self.passphrase_file.as_deref() == Some(Path::new("-"))
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passphrase_prompt_checks_confirmation_match() {
        let prompt = Passphrase { passphrase_prompt: true, passphrase_file: None };

        let mut matching = ["secret", "secret"].into_iter();
        let value = prompt
            .read_with(|_| Ok(Zeroizing::new(matching.next().unwrap().to_owned())))
            .expect("matching passphrases should succeed");
        assert!(value.as_str() == "secret", "returned passphrase did not match input");

        let mut mismatched = ["secret", "different"].into_iter();
        match prompt.read_with(|_| Ok(Zeroizing::new(mismatched.next().unwrap().to_owned()))) {
            Ok(_) => panic!("mismatched passphrases should fail"),
            Err(err) => assert!(err.to_string().contains("passphrases do not match")),
        }
    }

    #[test]
    fn passphrase_defaults_to_empty_without_prompt() {
        let default = Passphrase { passphrase_prompt: false, passphrase_file: None };
        let value = default
            .read_with(|_| unreachable!("should not prompt by default"))
            .expect("default passphrase should succeed");
        assert!(value.is_empty());
    }

    #[test]
    fn passphrase_detects_stdin_source() {
        let stdin =
            Passphrase { passphrase_prompt: false, passphrase_file: Some(PathBuf::from("-")) };
        let file = Passphrase {
            passphrase_prompt: false,
            passphrase_file: Some(PathBuf::from("passphrase.txt")),
        };
        let none = Passphrase { passphrase_prompt: false, passphrase_file: None };

        assert!(stdin.uses_stdin());
        assert!(!file.uses_stdin());
        assert!(!none.uses_stdin());
    }
}
