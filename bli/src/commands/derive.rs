use std::{fmt, str::FromStr};

use anyhow::{Result, anyhow, ensure};
use bip0032::DerivationPath;
use clap::{Args, error::ErrorKind};
use serde::Serialize;
use zeroize::Zeroizing;

use crate::{
    args::{Input, Output},
    key::{Key, Network},
};

#[derive(Args)]
pub struct Derive {
    /// Derivation path: m/... from a master key, or a relative path such as 0/1.
    #[arg(short = 'p', long, value_name = "PATH")]
    pub path: PathArg,

    #[command(flatten)]
    pub input: Input,

    /// Network for hex seed input only (default: mainnet). Extended keys retain their version.
    #[arg(long, value_enum)]
    pub network: Option<Network>,

    #[command(flatten)]
    pub output: Output,
}

#[derive(Clone)]
pub struct PathArg {
    path: DerivationPath,
    absolute: bool,
}

impl FromStr for PathArg {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        let path = value
            .parse::<DerivationPath>()
            .map_err(|error| format!("invalid derivation path: {}", error.message()))?;
        let absolute =
            matches!(value, "m" | "M") || value.starts_with("m/") || value.starts_with("M/");
        Ok(Self { path, absolute })
    }
}

#[derive(Serialize)]
struct Derived<'a> {
    private_key: Option<&'a str>,
    public_key: &'a str,
}

impl fmt::Display for Derived<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(private) = self.private_key {
            writeln!(f, "private: {private}")?;
        }
        write!(f, "public: {}", self.public_key)
    }
}

impl Derive {
    pub fn run(self) -> Result<()> {
        let input = self.input.read("Hex seed or extended key: ")?;
        let value = input.trim();
        ensure!(!value.is_empty(), "input is empty; expected a hex seed or extended key");

        let key = if value.starts_with("0x")
            || value.starts_with("0X")
            || value.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            let seed =
                Zeroizing::new(const_hex::decode(value).map_err(|_| {
                    anyhow!("invalid hex seed: expected an even number of hex digits")
                })?);
            Key::from_seed(&seed, self.network.unwrap_or(Network::Mainnet))?
        } else {
            let key = Key::parse(value)?;
            ensure!(
                self.network.is_none(),
                clap::Error::raw(
                    ErrorKind::ArgumentConflict,
                    "--network only applies to seed input; extended keys retain their version",
                )
            );
            key
        };

        let child = key.derive(&self.path.path, self.path.absolute)?;

        let encoded = child.encode()?;
        self.output.write(&Derived {
            private_key: encoded.private.as_deref().map(String::as_str),
            public_key: &encoded.public,
        })
    }
}
