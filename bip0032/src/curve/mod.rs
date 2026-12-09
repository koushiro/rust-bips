//! Curve abstractions and specific curve implementations.

use core::error::Error;

/// Curve parameters for HD derivation.
pub trait Curve {
    /// HMAC key for master key derivation.
    const HMAC_KEY: &'static [u8];

    /// Curve public key type.
    type PublicKey: CurvePublicKey;
    /// Curve private key type.
    type PrivateKey: CurvePrivateKey<PublicKey = Self::PublicKey>;
}

/// Public key capabilities for a curve.
pub trait CurvePublicKey: Clone {
    /// Backend-specific error type.
    type Error: Error + Send + Sync + 'static;
    /// Serialized key representation.
    type Bytes: AsRef<[u8]> + Clone;

    /// Parses a public key from bytes.
    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error>;

    /// Serializes a public key to bytes.
    fn to_bytes(&self) -> Self::Bytes;
}

/// Private key capabilities for a curve.
pub trait CurvePrivateKey: Clone {
    /// Backend-specific error type.
    type Error: Error + Send + Sync + 'static;
    /// Corresponding public key type.
    type PublicKey: CurvePublicKey<Error = Self::Error>;
    /// Serialized key representation.
    type Bytes: AsRef<[u8]> + Clone;

    /// Parses a private key from bytes.
    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error>;

    /// Serializes a private key to bytes.
    fn to_bytes(&self) -> Self::Bytes;

    /// Returns the corresponding public key.
    fn to_public(&self) -> Self::PublicKey;

    /// Zeroizes this private key in place.
    ///
    /// Backends whose private key type already implements [`zeroize::ZeroizeOnDrop`]
    /// may leave this method empty since `Drop` handles cleanup.
    fn zeroize(&mut self);
}

/// Keys that support tweak addition.
pub trait TweakableKey: Sized {
    /// Backend-specific error type.
    type Error: Error + Send + Sync + 'static;

    /// Returns a tweaked key.
    fn add_tweak(&self, tweak: &[u8; 32]) -> Result<Self, Self::Error>;
}

/// Marker trait for BIP32-encodable curves.
pub trait Bip32Curve:
    Curve<
        PublicKey: CurvePublicKey<Bytes = [u8; 33]> + TweakableKey,
        PrivateKey: CurvePrivateKey<Bytes = [u8; 32]> + TweakableKey,
    >
{
}

mod error;
#[cfg(feature = "slip10")]
mod slip10;

pub use self::error::CurveError;
#[cfg(feature = "slip10")]
#[cfg_attr(docsrs, doc(cfg(feature = "slip10")))]
pub use self::slip10::*;

#[cfg(feature = "slip10")]
#[cfg_attr(docsrs, doc(cfg(feature = "slip10")))]
pub mod ed25519;
#[cfg(feature = "slip10")]
#[cfg_attr(docsrs, doc(cfg(feature = "slip10")))]
pub mod nist256p1;
pub mod secp256k1;
