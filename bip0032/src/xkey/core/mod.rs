//! Shared extended key functionality.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha512;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

mod private;
mod public;

pub use self::{private::ExtendedPrivateKey, public::ExtendedPublicKey};
use crate::{
    error::{Error, ErrorKind, Result},
    path::ChildNumber,
};

/// Minimum BIP-0032 / SLIP-0010 seed length in bytes (128 bits).
pub(crate) const MIN_SEED_LENGTH: usize = 16;
/// Maximum BIP-0032 / SLIP-0010 seed length in bytes (512 bits).
pub(crate) const MAX_SEED_LENGTH: usize = 64;

pub(crate) fn validate_seed(seed: &[u8]) -> Result<()> {
    if !(MIN_SEED_LENGTH..=MAX_SEED_LENGTH).contains(&seed.len()) {
        return Err(Error::new(
            ErrorKind::InvalidSeed,
            "seed length must be between 16 and 64 bytes",
        )
        .with_context("seed_len", seed.len()));
    }
    Ok(())
}

/// Common metadata for extended keys (depth, parent link, and chain code).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ExtendedKeyMetadata {
    pub(crate) depth: u8,
    pub(crate) parent_fingerprint: [u8; 4],
    pub(crate) child_number: ChildNumber,
    pub(crate) chain_code: [u8; 32],
}

impl ExtendedKeyMetadata {
    pub(crate) const fn master(chain_code: [u8; 32]) -> Self {
        Self {
            depth: 0,
            parent_fingerprint: [0u8; 4],
            child_number: ChildNumber::from_bytes([0u8; 4]),
            chain_code,
        }
    }
}

impl Drop for ExtendedKeyMetadata {
    fn drop(&mut self) {
        self.chain_code.zeroize();
    }
}

impl ZeroizeOnDrop for ExtendedKeyMetadata {}

pub(crate) fn key_fingerprint(public_key_bytes: &[u8]) -> [u8; 4] {
    use sha2::Digest;

    // Extended keys can be identified by the Hash160 (RIPEMD160 after SHA256) of
    // the serialized ECDSA public key K, ignoring the chain code.
    let hash = sha2::Sha256::digest(public_key_bytes);
    let identifier = ripemd::Ripemd160::digest(hash);

    // the first 32 bits of the identifier are called the key fingerprint
    let mut out = [0u8; 4];
    out.copy_from_slice(&identifier[..4]);
    out
}

pub(crate) fn derive_master_key_parts(
    domain: &[u8],
    seed: &[u8],
) -> (Zeroizing<[u8; 32]>, Zeroizing<[u8; 32]>) {
    hmac_sha512_split(domain, |mac| mac.update(seed))
}

pub(crate) fn hmac_sha512_split(
    key: &[u8],
    f: impl FnOnce(&mut Hmac<Sha512>),
) -> (Zeroizing<[u8; 32]>, Zeroizing<[u8; 32]>) {
    {
        // Ensure `sha2/zeroize` is enabled so `Hmac<Sha512>` clears its internal SHA-512 state on drop.
        const fn assert_zeroize_on_drop<T: ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<sha2::block_api::Sha512VarCore>();
    }

    let mut mac = Hmac::<Sha512>::new_from_slice(key)
        .expect("HMAC-SHA512 must accept the provided key length");

    f(&mut mac);

    let mut output = mac.finalize().into_bytes();
    debug_assert_eq!(output.len(), 64, "HMAC-SHA512 should produce a 64-byte output");

    let mut left = Zeroizing::new([0u8; 32]);
    let mut right = Zeroizing::new([0u8; 32]);
    left.copy_from_slice(&output[..32]);
    right.copy_from_slice(&output[32..]);
    output.as_mut_slice().zeroize();

    (left, right)
}
