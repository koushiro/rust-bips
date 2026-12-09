pub mod derive;
pub mod generate;
pub mod inspect;
pub mod seed;

use clap::Subcommand;

use self::{derive::Derive, generate::Generate, inspect::Inspect, seed::Seed};

#[derive(Subcommand)]
pub enum Command {
    /// Generate a mnemonic, its entropy, and a BIP39 seed with an optional passphrase.
    #[command(visible_alias = "gen")]
    Generate(Generate),

    /// Derive a BIP39 seed from an existing mnemonic and an optional passphrase.
    Seed(Seed),

    /// Validate and describe a mnemonic or extended key.
    #[command(visible_alias = "info")]
    Inspect(Inspect),

    /// Derive extended keys from a hex seed or an extended key.
    Derive(Derive),
}
