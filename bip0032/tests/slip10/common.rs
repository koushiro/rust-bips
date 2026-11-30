#![cfg(feature = "slip10")]
#![allow(dead_code)]

use bip0032::{DerivationPath, ExtendedPrivateKey, HardenedDerivationPath, curve::*, slip10::*};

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
