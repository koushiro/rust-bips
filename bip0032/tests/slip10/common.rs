#![cfg(feature = "slip10")]
#![allow(dead_code)]

use bip0032::{
    ChildNumber, DerivationPath, ErrorKind, ExtendedPrivateKey, HardenedChildNumber,
    HardenedDerivationPath, curve::*, slip10::*,
};

pub struct Case {
    pub path: &'static str,
    pub fingerprint: &'static str,
    pub chain_code: &'static str,
    pub private: &'static str,
    pub public: &'static str,
}

pub fn decode_hex<const N: usize>(value: &str) -> [u8; N] {
    let bytes = const_hex::decode(value).expect("hex decode failed");
    assert_eq!(bytes.len(), N, "unexpected hex length for {value}");
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes);
    out
}

pub fn assert_hardened_private_case<C: Slip10HardenedCurve>(seed: &str, case: &Case) {
    let seed = const_hex::decode(seed).expect("seed hex decode failed");
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();
    let path = case.path.parse::<HardenedDerivationPath>().unwrap();
    let derived = master.derive_slip10_hardened_path(&path).unwrap();

    assert_eq!(derived.parent_fingerprint(), decode_hex(case.fingerprint));
    assert_eq!(derived.chain_code(), decode_hex(case.chain_code));

    let private_bytes = derived.to_bytes();
    assert_eq!(private_bytes.as_ref(), &decode_hex::<32>(case.private));

    let public_bytes = derived.public_key().to_bytes();
    assert_eq!(public_bytes, decode_hex(case.public));
}

pub fn assert_private_case<C: Slip10Curve>(seed: &str, case: &Case) {
    let seed = const_hex::decode(seed).expect("seed hex decode failed");
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();
    let path = case.path.parse::<DerivationPath>().unwrap();
    let derived = master.derive_slip10_path(&path).unwrap();

    assert_eq!(derived.parent_fingerprint(), decode_hex(case.fingerprint));
    assert_eq!(derived.chain_code(), decode_hex(case.chain_code));

    let private_bytes = derived.to_bytes();
    assert_eq!(private_bytes.as_ref(), &decode_hex::<32>(case.private));

    let public_bytes = derived.public_key().to_bytes();
    assert_eq!(public_bytes, decode_hex(case.public));
}

pub fn assert_public_case<C: Slip10Curve>(seed: &str, case: &Case) {
    let seed = const_hex::decode(seed).expect("seed hex decode failed");
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();
    let master_public = master.public_key();
    let path = case.path.parse::<DerivationPath>().unwrap();
    let derived = master_public.derive_slip10_path(&path).unwrap();

    assert_eq!(derived.parent_fingerprint(), decode_hex(case.fingerprint));
    assert_eq!(derived.chain_code(), decode_hex(case.chain_code));

    let public_bytes = derived.to_bytes();
    assert_eq!(public_bytes, decode_hex(case.public));
}

pub fn assert_seed_length_bounds<C: Curve<PrivateKey: CurvePrivateKey<Bytes = [u8; 32]>>>() {
    for len in [0, 15, 65, 128] {
        let err = ExtendedPrivateKey::<C>::new_slip10(&vec![0x42; len]).err().unwrap();
        assert_eq!(err.kind(), ErrorKind::InvalidSeed);
    }
    for len in [16, 32, 64] {
        assert!(ExtendedPrivateKey::<C>::new_slip10(&vec![0x42; len]).is_ok());
    }
}

pub fn assert_hardened_depth_overflow<C: Slip10HardenedCurve>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();
    let deep_path = HardenedDerivationPath::from(vec![HardenedChildNumber::new(0).unwrap(); 255]);
    let depth_255 = master.derive_slip10_hardened_path(&deep_path).unwrap();
    assert_eq!(depth_255.depth(), 255);

    let err = depth_255
        .derive_slip10_hardened_child(HardenedChildNumber::new(0).unwrap())
        .err()
        .unwrap();
    assert_eq!(err.kind(), ErrorKind::InvalidDerivation);
}

pub fn assert_depth_overflow<C: Slip10Curve>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();
    let deep_path = DerivationPath::from(vec![ChildNumber::new(0, true).unwrap(); 255]);
    let depth_255 = master.derive_slip10_path(&deep_path).unwrap();
    assert_eq!(depth_255.depth(), 255);

    let err = depth_255.derive_slip10_child(ChildNumber::new(0, true).unwrap()).err().unwrap();
    assert_eq!(err.kind(), ErrorKind::InvalidDerivation);

    let pub_err = depth_255
        .public_key()
        .derive_slip10_child(ChildNumber::new(0, false).unwrap())
        .err()
        .unwrap();
    assert_eq!(pub_err.kind(), ErrorKind::InvalidDerivation);
}

pub fn assert_zero_tweak<C: Slip10Curve>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<C>::new_slip10(&seed).unwrap();

    let zero_tweak = [0u8; 32];
    let priv_bytes = master.to_bytes();
    let sk = <C::PrivateKey as CurvePrivateKey>::from_bytes(&priv_bytes).ok().unwrap();
    let sk_tweaked = sk.add_tweak(&zero_tweak).ok().unwrap();
    assert_eq!(CurvePrivateKey::to_bytes(&sk_tweaked), *priv_bytes);

    let pk = sk.to_public();
    let pk_tweaked = pk.add_tweak(&zero_tweak).ok().unwrap();
    assert_eq!(CurvePublicKey::to_bytes(&pk_tweaked), CurvePublicKey::to_bytes(&pk));
}
