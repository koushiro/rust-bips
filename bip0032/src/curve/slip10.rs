//! SLIP-0010 curve marker traits.

use super::{Curve, CurvePrivateKey, CurvePublicKey, TweakableKey};

/// Marker trait for SLIP-0010 curves with full (hardened, non-hardened, and public) derivation.
pub trait Slip10Curve:
    Curve<
        PublicKey: CurvePublicKey<Bytes = [u8; 33]> + TweakableKey,
        PrivateKey: CurvePrivateKey<Bytes = [u8; 32]> + TweakableKey,
    >
{
}

/// Marker trait for SLIP-0010 curves that only allow hardened derivation.
pub trait Slip10HardenedCurve:
    Curve<PublicKey: CurvePublicKey<Bytes = [u8; 33]>, PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>>
{
}
