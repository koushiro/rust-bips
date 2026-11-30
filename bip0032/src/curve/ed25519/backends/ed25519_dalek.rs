use ed25519_dalek::{SigningKey, VerifyingKey};
use zeroize::Zeroizing;

use crate::curve::{
    CurveError, CurvePrivateKey, CurvePublicKey,
    ed25519::{Ed25519Backend, ed25519_pubkey_from_slip10_bytes, ed25519_pubkey_to_slip10_bytes},
};

/// Ed25519 backend powered by the [`ed25519-dalek`](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek) crate.
pub struct Ed25519DalekBackend;

impl CurvePublicKey for VerifyingKey {
    type Error = CurveError;
    type Bytes = [u8; 33];

    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error> {
        let raw = ed25519_pubkey_from_slip10_bytes(bytes)?;
        VerifyingKey::from_bytes(&raw).map_err(CurveError::new)
    }

    fn to_bytes(&self) -> Self::Bytes {
        ed25519_pubkey_to_slip10_bytes(&self.to_bytes())
    }
}

impl CurvePrivateKey for SigningKey {
    type Error = CurveError;
    type PublicKey = VerifyingKey;
    type Bytes = [u8; 32];

    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error> {
        Ok(SigningKey::from_bytes(bytes))
    }

    fn to_bytes(&self) -> Zeroizing<Self::Bytes> {
        Zeroizing::new(self.to_bytes())
    }

    fn to_public(&self) -> Self::PublicKey {
        self.verifying_key()
    }

    fn zeroize(&mut self) {
        // `ed25519_dalek::SigningKey` implements `ZeroizeOnDrop`, so `Drop` handles cleanup.
        const fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<Self>();
    }
}

impl Ed25519Backend for Ed25519DalekBackend {
    type PublicKey = VerifyingKey;
    type PrivateKey = SigningKey;
}
