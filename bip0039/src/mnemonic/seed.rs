//! Seed derivation for BIP-0039.
//!
//! This module contains the PBKDF2-HMAC-SHA512 logic for turning a normalized mnemonic phrase
//! into a 64-byte seed.

#[cfg(not(feature = "std"))]
use alloc::string::String;

use hmac::Hmac;
use sha2::Sha512;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfkd_quick};
use zeroize::{ZeroizeOnDrop, Zeroizing};

const PBKDF2_ROUNDS: u32 = 2048;
const PBKDF2_BYTES: usize = 64;
const SALT_PREFIX: &str = "mnemonic";
const SALT_STACK_CAP: usize = 128;

/// Derives a 64-byte seed from a normalized mnemonic phrase and a passphrase.
///
/// Notes:
/// - `normalized_phrase` must already be normalized to UTF-8 NFKD.
/// - The salt is `"mnemonic{passphrase}"`, normalized to UTF-8 NFKD.
pub fn to_seed(normalized_phrase: &str, passphrase: &str) -> [u8; 64] {
    {
        // Ensure `sha2/zeroize` is enabled so `Hmac<Sha512>` clears its internal SHA-512 state on drop.
        const fn assert_zeroize_on_drop<T: ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<sha2::block_api::Sha512VarCore>();
    }

    // Use PBKDF2-HMAC-SHA512 with the NFKD-normalized mnemonic sentence as the password
    // and NFKD-normalized `"mnemonic" + passphrase` as the salt (2048 iterations, 64-byte key).
    let derive = |salt: &[u8]| {
        let mut seed = [0u8; PBKDF2_BYTES];
        pbkdf2::pbkdf2::<Hmac<Sha512>>(
            normalized_phrase.as_bytes(),
            salt,
            PBKDF2_ROUNDS,
            &mut seed,
        )
        .expect("HMAC can be initialized with any key length");
        seed
    };

    // Fast path 1: empty passphrase needs no allocation or normalization.
    if passphrase.is_empty() {
        return derive(SALT_PREFIX.as_bytes());
    }

    // Fast path 2: short ASCII passphrase fits in a stack buffer with no heap allocation.
    let salt_len = SALT_PREFIX.len().saturating_add(passphrase.len());
    if passphrase.is_ascii() && salt_len <= SALT_STACK_CAP {
        let mut salt_buf = Zeroizing::new([0u8; SALT_STACK_CAP]);
        salt_buf[..SALT_PREFIX.len()].copy_from_slice(SALT_PREFIX.as_bytes());
        salt_buf[SALT_PREFIX.len()..salt_len].copy_from_slice(passphrase.as_bytes());
        return derive(&salt_buf[..salt_len]);
    }

    // General path: `"mnemonic"` ends with ASCII starter `'c'` (CCC = 0), so NFKD distributes
    // across concatenation: `NFKD("mnemonic" + passphrase) == "mnemonic" + NFKD(passphrase)`.
    let salt = {
        let mut s = Zeroizing::new(String::with_capacity(salt_len));
        s.push_str(SALT_PREFIX);
        if passphrase.is_ascii() || is_nfkd_quick(passphrase.chars()) == IsNormalized::Yes {
            s.push_str(passphrase);
        } else {
            s.extend(passphrase.nfkd());
        }
        s
    };

    derive(salt.as_bytes())
}
