#[cfg(not(feature = "std"))]
use alloc::{format, string::String};
use core::{fmt, str::FromStr};

use hmac::Mac;
use zeroize::{ZeroizeOnDrop, Zeroizing};

use super::*;
use crate::{
    curve::{Bip32Curve, Curve, CurvePrivateKey, CurvePublicKey, TweakableKey},
    error::{Error, ErrorKind, Result},
    path::{ChildNumber, DerivationPath},
    xkey::payload::*,
};

/// A BIP32 extended private key.
pub struct ExtendedPrivateKey<C: Curve> {
    /// 41 bytes: the metadata for extended key (depth, parent link, and chain code).
    pub(crate) meta: ExtendedKeyMetadata,
    /// Private key data.
    pub(crate) private_key: C::PrivateKey,
}

impl<C: Curve> Clone for ExtendedPrivateKey<C> {
    fn clone(&self) -> Self {
        Self { meta: self.meta.clone(), private_key: self.private_key.clone() }
    }
}

impl<C: Curve> fmt::Debug for ExtendedPrivateKey<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExtendedPrivateKey")
            .field("depth", &self.meta.depth)
            .field("parent_fingerprint", &self.meta.parent_fingerprint)
            .field("child_number", &self.meta.child_number)
            .finish_non_exhaustive()
    }
}

impl<C: Curve> Drop for ExtendedPrivateKey<C> {
    fn drop(&mut self) {
        CurvePrivateKey::zeroize(&mut self.private_key);
    }
}

impl<C: Curve> ZeroizeOnDrop for ExtendedPrivateKey<C> {}

impl<C: Curve> ExtendedPrivateKey<C> {
    /// Generates a master extended private key from a seed.
    ///
    /// Per BIP-0032, `seed` must be between 16 and 64 bytes (128 to 512 bits) in length.
    pub fn new(seed: &[u8]) -> Result<Self>
    where
        C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>,
    {
        validate_seed(seed)?;

        let (master_key, chain_code) = derive_master_key_parts(C::HMAC_KEY, seed);

        let meta = ExtendedKeyMetadata::master(*chain_code);

        let private_key =
            <C::PrivateKey as CurvePrivateKey>::from_bytes(&master_key).map_err(|err| {
                Error::new(ErrorKind::InvalidKeyData, "invalid master key derived from seed")
                    .with_context("seed_len", seed.len())
                    .set_source(err)
            })?;

        Ok(Self { meta, private_key })
    }

    /// Returns the corresponding extended public key.
    pub fn public_key(&self) -> ExtendedPublicKey<C> {
        ExtendedPublicKey { meta: self.meta.clone(), public_key: self.private_key.to_public() }
    }
}

impl<C: Curve> ExtendedPrivateKey<C> {
    /// Returns the number of derivation steps from the master key.
    pub const fn depth(&self) -> u8 {
        self.meta.depth
    }

    /// Returns the child number used to derive this key (zero for the master key).
    pub const fn child_number(&self) -> ChildNumber {
        self.meta.child_number
    }

    /// Returns the fingerprint of the parent's key.
    pub const fn parent_fingerprint(&self) -> [u8; 4] {
        self.meta.parent_fingerprint
    }

    /// Returns the chain code for this key.
    pub const fn chain_code(&self) -> [u8; 32] {
        self.meta.chain_code
    }

    /// Returns the private key bytes.
    ///
    /// # Security
    ///
    /// Exposes raw private key material without automatic zeroization on the returned value.
    /// Wrap it in [`zeroize::Zeroizing`] or wipe it explicitly when it is no longer needed.
    pub fn to_bytes(&self) -> <C::PrivateKey as CurvePrivateKey>::Bytes {
        CurvePrivateKey::to_bytes(&self.private_key)
    }

    pub(crate) fn private_key_bytes(&self) -> Zeroizing<<C::PrivateKey as CurvePrivateKey>::Bytes>
    where
        <C::PrivateKey as CurvePrivateKey>::Bytes: zeroize::Zeroize,
    {
        Zeroizing::new(CurvePrivateKey::to_bytes(&self.private_key))
    }
}

impl<C: Bip32Curve> ExtendedPrivateKey<C> {
    fn _derive_child(&self, child: ChildNumber, compute_fingerprint: bool) -> Result<Self> {
        let depth = self.meta.depth.checked_add(1).ok_or_else(|| {
            Error::new(ErrorKind::InvalidDerivation, "maximum derivation depth exceeded")
        })?;

        let hardened = child.is_hardened();
        // Cache the serialized parent public key when computed for non-hardened HMAC input so
        // fingerprint calculation can reuse it without a second `to_public()` scalar multiply.
        let mut parent_public_bytes = None;

        let (left, right) = hmac_sha512_split(&self.meta.chain_code, |mac| {
            if hardened {
                let private_bytes = self.private_key_bytes();
                mac.update(&[0u8]);
                mac.update(private_bytes.as_ref());
                mac.update(&child.to_bytes());
            } else {
                let public_bytes = CurvePublicKey::to_bytes(&self.private_key.to_public());
                mac.update(public_bytes.as_ref());
                mac.update(&child.to_bytes());
                parent_public_bytes = Some(public_bytes);
            }
        });

        let child_private_key = self.private_key.add_tweak(&left).map_err(|err| {
            Error::new(ErrorKind::InvalidDerivation, "invalid child private key")
                .with_context("child_index", child.index())
                .with_context("hardened", hardened)
                .set_source(err)
        })?;

        let parent_fingerprint = if compute_fingerprint {
            let public_bytes = parent_public_bytes
                .unwrap_or_else(|| CurvePublicKey::to_bytes(&self.private_key.to_public()));
            key_fingerprint(public_bytes.as_ref())
        } else {
            [0u8; 4]
        };

        let meta = ExtendedKeyMetadata {
            depth,
            parent_fingerprint,
            child_number: child,
            chain_code: *right,
        };

        Ok(Self { meta, private_key: child_private_key })
    }

    /// Derives a child extended private key.
    pub fn derive_child(&self, child: ChildNumber) -> Result<Self> {
        self._derive_child(child, true)
    }

    /// Derives a child extended private key along a path.
    pub fn derive_path(&self, path: &DerivationPath) -> Result<Self> {
        let Some((last, intermediates)) = path.children().split_last() else {
            return Ok(self.clone());
        };

        // Only the final key retains `parent_fingerprint`, so intermediate steps skip fingerprint
        // calculation (and skip `to_public()` altogether on intermediate hardened steps).
        let mut key = self.clone();
        for &child in intermediates {
            key = key._derive_child(child, false)?;
        }
        key._derive_child(*last, true)
    }
}

// BIP32 encoding & decoding
impl<C: Bip32Curve> ExtendedPrivateKey<C> {
    /// Encodes this key as a Base58Check string with the specified version bytes.
    ///
    /// # Security
    ///
    /// Exposes serialized private key material without automatic zeroization on the returned
    /// `String`. Wrap it in [`zeroize::Zeroizing`] or wipe it explicitly when it is no longer
    /// needed.
    pub fn encode(&self, version: Version) -> Result<String> {
        if !version.is_private() {
            return Err(Error::new(ErrorKind::InvalidVersion, "expected private version bytes")
                .with_context("version", version));
        }

        let private_bytes = self.private_key_bytes();
        let mut key_data = Zeroizing::new([0u8; 33]);
        key_data[1..].copy_from_slice(private_bytes.as_ref());

        Ok(ExtendedKeyPayload::encode(version, &self.meta, &key_data))
    }

    /// Decodes a Base58Check-encoded extended private key along with its version bytes.
    pub fn decode(encoded: &str) -> Result<(Self, Version)> {
        let payload = ExtendedKeyPayload::decode(encoded)?;
        if !payload.version.is_private() {
            return Err(Error::new(ErrorKind::InvalidVersion, "extended key is not private")
                .with_context("version", payload.version));
        }

        let mut raw = Zeroizing::new([0u8; 32]);
        raw.copy_from_slice(&payload.key_data[1..]);

        let private_key = <C::PrivateKey as CurvePrivateKey>::from_bytes(&*raw).map_err(|err| {
            Error::new(ErrorKind::InvalidKeyData, "invalid private key data")
                .with_context("key_prefix", format!("0x{:02x}", payload.key_data[0]))
                .set_source(err)
        })?;

        Ok((Self { meta: payload.meta.clone(), private_key }, payload.version))
    }
}

impl<C: Bip32Curve> FromStr for ExtendedPrivateKey<C> {
    type Err = Error;

    fn from_str(encoded: &str) -> Result<Self> {
        Self::decode(encoded).map(|(key, _)| key)
    }
}
