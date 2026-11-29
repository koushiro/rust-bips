#![doc = include_str!("../../SLIP-0010.md")]

use hmac::Mac;
use zeroize::Zeroizing;

use crate::{
    curve::*,
    error::{Error, ErrorKind, Result},
    path::{ChildNumber, DerivationPath, HardenedChildNumber, HardenedDerivationPath},
    xkey::core::*,
};

/// SLIP-0010 master key generation.
pub trait Slip10MasterKey {
    /// Generates a SLIP-0010 master private key from a seed.
    fn new_slip10(seed: &[u8]) -> Result<Self>
    where
        Self: Sized;
}

/// Hardened-only SLIP-0010 derivation for private keys.
pub trait Slip10HardenedOnlyDerivation {
    /// Derives a hardened child extended private key (SLIP-0010).
    fn derive_slip10_child(&self, child: HardenedChildNumber) -> Result<Self>
    where
        Self: Sized;

    /// Derives a hardened child extended private key along a path (SLIP-0010).
    fn derive_slip10_path(&self, path: &HardenedDerivationPath) -> Result<Self>
    where
        Self: Sized;
}

/// Non-hardened SLIP-0010 derivation for public/private keys.
pub trait Slip10NonHardenedDerivation {
    /// Derives a child extended public/private key (SLIP-0010).
    fn derive_slip10_child(&self, child: ChildNumber) -> Result<Self>
    where
        Self: Sized;

    /// Derives a child extended public/private key along a path (SLIP-0010).
    fn derive_slip10_path(&self, path: &DerivationPath) -> Result<Self>
    where
        Self: Sized;
}

impl<C> Slip10MasterKey for ExtendedPrivateKey<C>
where
    C: Slip10Curve,
    C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>,
{
    fn new_slip10(seed: &[u8]) -> Result<Self> {
        let (mut left, mut right) = derive_master_key_parts(C::HMAC_KEY, seed);

        let mut retry_buf = Zeroizing::new([0u8; 64]);
        loop {
            match <C::PrivateKey as CurvePrivateKey>::from_bytes(&left) {
                Ok(private_key) => {
                    let meta = ExtendedKeyMetadata {
                        depth: 0,
                        parent_fingerprint: [0u8; 4],
                        child_number: 0,
                        chain_code: *right,
                    };
                    return Ok(Self { meta, private_key });
                },
                Err(_) => {
                    retry_buf[..32].copy_from_slice(&*left);
                    retry_buf[32..].copy_from_slice(&*right);
                    (left, right) = derive_master_key_parts(C::HMAC_KEY, &*retry_buf);
                },
            }
        }
    }
}

impl<C> ExtendedPrivateKey<C>
where
    C: Slip10HardenedOnlyCurve,
    C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>,
{
    fn _derive_slip10_hardened_child(
        &self,
        child: HardenedChildNumber,
        compute_fingerprint: bool,
    ) -> Result<Self> {
        let depth = self.meta.depth.checked_add(1).ok_or_else(|| {
            Error::new(ErrorKind::InvalidDerivation, "maximum derivation depth exceeded")
        })?;

        let mut data = Zeroizing::new([0u8; 1 + 32 + 4]);
        data[1..33].copy_from_slice(CurvePrivateKey::to_bytes(&self.private_key).as_ref());
        data[33..].copy_from_slice(&child.to_bytes());

        loop {
            let (left, right) = hmac_sha512_split(&self.meta.chain_code, |mac| {
                mac.update(data.as_ref());
            });

            match <C::PrivateKey as CurvePrivateKey>::from_bytes(&left) {
                Ok(private_key) => {
                    let parent_fingerprint = if compute_fingerprint {
                        let parent_public = self.private_key.to_public();
                        let parent_public_bytes = CurvePublicKey::to_bytes(&parent_public);
                        key_fingerprint(parent_public_bytes.as_ref())
                    } else {
                        [0u8; 4]
                    };

                    let meta = ExtendedKeyMetadata {
                        depth,
                        parent_fingerprint,
                        child_number: ChildNumber::from(child).into(),
                        chain_code: *right,
                    };

                    return Ok(Self { meta, private_key });
                },
                Err(_) => {
                    data[0] = 0x01;
                    data[1..33].copy_from_slice(&*right);
                },
            }
        }
    }
}

impl<C> Slip10HardenedOnlyDerivation for ExtendedPrivateKey<C>
where
    C: Slip10HardenedOnlyCurve,
    C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>,
{
    fn derive_slip10_child(&self, child: HardenedChildNumber) -> Result<Self> {
        self._derive_slip10_hardened_child(child, true)
    }

    fn derive_slip10_path(&self, path: &HardenedDerivationPath) -> Result<Self> {
        let Some((last, intermediates)) = path.children().split_last() else {
            return Ok(self.clone());
        };

        // Only the final key retains `parent_fingerprint`, so intermediate hardened steps skip
        // both `to_public()` and fingerprint calculation.
        let mut key = self.clone();
        for &child in intermediates {
            key = key._derive_slip10_hardened_child(child, false)?;
        }
        key._derive_slip10_hardened_child(*last, true)
    }
}

impl<C> ExtendedPrivateKey<C>
where
    C: Slip10NonHardenedCurve,
    C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]> + TweakableKey,
    C::PublicKey: CurvePublicKey<Bytes = [u8; 33]>,
{
    fn _derive_slip10_child(&self, child: ChildNumber, compute_fingerprint: bool) -> Result<Self> {
        let depth = self.meta.depth.checked_add(1).ok_or_else(|| {
            Error::new(ErrorKind::InvalidDerivation, "maximum derivation depth exceeded")
        })?;

        let hardened = child.is_hardened();
        let child_bytes = child.to_bytes();

        let mut data = Zeroizing::new([0u8; 1 + 32 + 4]);
        // Cache the serialized parent public key when computed for non-hardened HMAC input so
        // fingerprint calculation can reuse it without a second `to_public()` scalar multiply.
        let parent_public_bytes = if hardened {
            let private_bytes = Zeroizing::new(CurvePrivateKey::to_bytes(&self.private_key));
            data[1..33].copy_from_slice(private_bytes.as_ref());
            data[33..].copy_from_slice(&child_bytes);
            None
        } else {
            let public_bytes = CurvePublicKey::to_bytes(&self.private_key.to_public());
            data[..33].copy_from_slice(public_bytes.as_ref());
            data[33..].copy_from_slice(&child_bytes);
            Some(public_bytes)
        };

        loop {
            let (left, right) = hmac_sha512_split(&self.meta.chain_code, |mac| {
                mac.update(data.as_ref());
            });

            match self.private_key.add_tweak(&left) {
                Ok(private_key) => {
                    let parent_fingerprint = if compute_fingerprint {
                        let public_bytes = parent_public_bytes.unwrap_or_else(|| {
                            CurvePublicKey::to_bytes(&self.private_key.to_public())
                        });
                        key_fingerprint(public_bytes.as_ref())
                    } else {
                        [0u8; 4]
                    };

                    let meta = ExtendedKeyMetadata {
                        depth,
                        parent_fingerprint,
                        child_number: child.into(),
                        chain_code: *right,
                    };

                    return Ok(Self { meta, private_key });
                },
                Err(_) => {
                    data[0] = 0x01;
                    data[1..33].copy_from_slice(&*right);
                },
            }
        }
    }
}

impl<C> Slip10NonHardenedDerivation for ExtendedPrivateKey<C>
where
    C: Slip10NonHardenedCurve,
    C::PrivateKey: CurvePrivateKey<Bytes = [u8; 32]> + TweakableKey,
    C::PublicKey: CurvePublicKey<Bytes = [u8; 33]>,
{
    fn derive_slip10_child(&self, child: ChildNumber) -> Result<Self> {
        self._derive_slip10_child(child, true)
    }

    fn derive_slip10_path(&self, path: &DerivationPath) -> Result<Self> {
        let Some((last, intermediates)) = path.children().split_last() else {
            return Ok(self.clone());
        };

        // Only the final key retains `parent_fingerprint`, so intermediate steps skip fingerprint
        // calculation (and skip `to_public()` altogether on intermediate hardened steps).
        let mut key = self.clone();
        for &child in intermediates {
            key = key._derive_slip10_child(child, false)?;
        }
        key._derive_slip10_child(*last, true)
    }
}

impl<C> ExtendedPublicKey<C>
where
    C: Slip10NonHardenedCurve,
    C::PublicKey: CurvePublicKey<Bytes = [u8; 33]> + TweakableKey,
{
    fn _derive_slip10_child(&self, child: ChildNumber, compute_fingerprint: bool) -> Result<Self> {
        let depth = self.meta.depth.checked_add(1).ok_or_else(|| {
            Error::new(ErrorKind::InvalidDerivation, "maximum derivation depth exceeded")
        })?;

        if child.is_hardened() {
            return Err(Error::new(
                ErrorKind::InvalidDerivation,
                "cannot derive hardened child from public key",
            )
            .with_context("child_index", child.index())
            .with_context("hardened", true));
        }

        let parent_public_bytes = CurvePublicKey::to_bytes(&self.public_key);
        let child_bytes = child.to_bytes();
        let mut data = Zeroizing::new([0u8; 1 + 32 + 4]);
        data[..33].copy_from_slice(parent_public_bytes.as_ref());
        data[33..].copy_from_slice(&child_bytes);

        loop {
            let (left, right) = hmac_sha512_split(&self.meta.chain_code, |mac| {
                mac.update(data.as_ref());
            });

            match self.public_key.add_tweak(&left) {
                Ok(public_key) => {
                    let parent_fingerprint = if compute_fingerprint {
                        key_fingerprint(parent_public_bytes.as_ref())
                    } else {
                        [0u8; 4]
                    };

                    let meta = ExtendedKeyMetadata {
                        depth,
                        parent_fingerprint,
                        child_number: child.into(),
                        chain_code: *right,
                    };

                    return Ok(Self { meta, public_key });
                },
                Err(_) => {
                    data[0] = 0x01;
                    data[1..33].copy_from_slice(&*right);
                },
            }
        }
    }
}

impl<C> Slip10NonHardenedDerivation for ExtendedPublicKey<C>
where
    C: Slip10NonHardenedCurve,
    C::PublicKey: CurvePublicKey<Bytes = [u8; 33]> + TweakableKey,
{
    fn derive_slip10_child(&self, child: ChildNumber) -> Result<Self> {
        self._derive_slip10_child(child, true)
    }

    fn derive_slip10_path(&self, path: &DerivationPath) -> Result<Self> {
        let Some((last, intermediates)) = path.children().split_last() else {
            return Ok(self.clone());
        };

        // Only the final key retains `parent_fingerprint`, so intermediate steps skip fingerprint
        // calculation.
        let mut key = self.clone();
        for &child in intermediates {
            key = key._derive_slip10_child(child, false)?;
        }
        key._derive_slip10_child(*last, true)
    }
}
