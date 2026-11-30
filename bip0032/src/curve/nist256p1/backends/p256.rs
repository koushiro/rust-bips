use p256::{
    NonZeroScalar, ProjectivePoint, PublicKey, Scalar, SecretKey,
    elliptic_curve::{Group, ff::PrimeField, sec1::ToSec1Point},
};
use zeroize::Zeroizing;

use crate::curve::{
    CurveError, CurvePrivateKey, CurvePublicKey, TweakableKey, nist256p1::Nist256p1Backend,
};

/// NIST P-256 backend powered by the [`p256`](https://github.com/RustCrypto/elliptic-curves/tree/master/p256) crate.
pub struct P256Backend;

impl CurvePublicKey for PublicKey {
    type Error = CurveError;
    type Bytes = [u8; 33];

    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error> {
        PublicKey::from_sec1_bytes(bytes).map_err(CurveError::new)
    }

    fn to_bytes(&self) -> Self::Bytes {
        let encoded = self.to_sec1_point(true);
        let mut out = [0u8; 33];
        out.copy_from_slice(encoded.as_bytes());
        out
    }
}

impl TweakableKey for PublicKey {
    type Error = CurveError;

    fn add_tweak(&self, tweak: &[u8; 32]) -> Result<Self, Self::Error> {
        let tweak_scalar = Zeroizing::new(scalar_from_bytes(tweak)?);
        let parent_point = self.as_affine();

        let child_point = ProjectivePoint::mul_by_generator(&tweak_scalar) + parent_point;
        let child_affine = child_point.to_affine();

        PublicKey::from_affine(child_affine).map_err(CurveError::new)
    }
}

impl CurvePrivateKey for SecretKey {
    type Error = CurveError;
    type PublicKey = PublicKey;
    type Bytes = [u8; 32];

    fn from_bytes(bytes: &Self::Bytes) -> Result<Self, Self::Error> {
        SecretKey::from_slice(bytes).map_err(CurveError::new)
    }

    fn to_bytes(&self) -> Zeroizing<Self::Bytes> {
        Zeroizing::new(self.to_bytes().into())
    }

    fn to_public(&self) -> Self::PublicKey {
        self.public_key()
    }

    fn zeroize(&mut self) {
        // `p256::SecretKey` implements `ZeroizeOnDrop`, so `Drop` handles cleanup.
        const fn assert_zeroize_on_drop<T: zeroize::ZeroizeOnDrop>() {}
        assert_zeroize_on_drop::<Self>();
    }
}

impl TweakableKey for SecretKey {
    type Error = CurveError;

    fn add_tweak(&self, tweak: &[u8; 32]) -> Result<Self, Self::Error> {
        let tweak_scalar = Zeroizing::new(scalar_from_bytes(tweak)?);
        let key_scalar = Zeroizing::new(self.to_nonzero_scalar());

        let child = Zeroizing::new(*tweak_scalar + **key_scalar);
        let child_nonzero = Zeroizing::new(
            Option::<NonZeroScalar>::from(NonZeroScalar::new(*child))
                .ok_or_else(|| CurveError::from("invalid child secret key"))?,
        );

        Ok(SecretKey::from(&*child_nonzero))
    }
}

impl Nist256p1Backend for P256Backend {
    type PublicKey = PublicKey;
    type PrivateKey = SecretKey;
}

fn scalar_from_bytes(bytes: &[u8; 32]) -> Result<Scalar, CurveError> {
    let scalar = Scalar::from_repr((*bytes).into());

    Option::<Scalar>::from(scalar).ok_or_else(|| CurveError::from("invalid tweak scalar"))
}
