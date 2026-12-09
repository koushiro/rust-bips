#![cfg(any(feature = "k256", feature = "secp256k1"))]

use bip0032::{
    ChildNumber, DerivationPath, ErrorKind, ExtendedPrivateKey, ExtendedPublicKey, KnownVersion,
    Version,
    curve::{CurvePrivateKey, CurvePublicKey, TweakableKey, secp256k1::*},
};

struct Case {
    seed: &'static str,
    path: &'static str,
    xpub: &'static str,
    xprv: &'static str,
}

type Curve<B> = Secp256k1Curve<B>;

fn run_case<B: Secp256k1Backend>(case: &Case) {
    let seed = const_hex::decode(case.seed).unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();

    let path = case.path.parse::<DerivationPath>().unwrap();
    let derived = master.derive_path(&path).unwrap();

    let expected_child = path.children().last().copied().map(u32::from).unwrap_or(0);
    assert_eq!(usize::from(derived.depth()), path.children().len());
    assert_eq!(u32::from(derived.child_number()), expected_child);
    let public = derived.public_key();
    assert_eq!(public.depth(), derived.depth());
    assert_eq!(public.child_number(), derived.child_number());
    let (decoded, version) = ExtendedPublicKey::<Curve<B>>::decode(case.xpub).unwrap();
    assert_eq!(version, Version::XPUB);
    assert_eq!(decoded.depth(), derived.depth());
    assert_eq!(decoded.child_number(), derived.child_number());

    let (decoded_prv, prv_version) = ExtendedPrivateKey::<Curve<B>>::decode(case.xprv).unwrap();
    assert_eq!(prv_version, Version::XPRV);
    assert_eq!(decoded_prv.depth(), derived.depth());
    assert_eq!(decoded_prv.child_number(), derived.child_number());

    let xpub = derived.public_key().encode(KnownVersion::Xpub.into_version()).unwrap();
    assert_eq!(xpub, case.xpub);
    let xprv = derived.encode(KnownVersion::Xprv.into_version()).unwrap();
    assert_eq!(xprv, case.xprv);
}

fn run_cases<B: Secp256k1Backend>(cases: &[Case]) {
    for case in cases {
        run_case::<B>(case);
    }
}

fn run_cases_for_all_backends(cases: &[Case]) {
    #[cfg(feature = "k256")]
    run_cases::<K256Backend>(cases);
    #[cfg(feature = "secp256k1")]
    run_cases::<Secp256k1FfiBackend>(cases);
}

#[test]
fn test_vector_1() {
    let cases = [
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m",
            xpub: "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8",
            xprv: "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi",
        },
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m/0H",
            xpub: "xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw",
            xprv: "xprv9uHRZZhk6KAJC1avXpDAp4MDc3sQKNxDiPvvkX8Br5ngLNv1TxvUxt4cV1rGL5hj6KCesnDYUhd7oWgT11eZG7XnxHrnYeSvkzY7d2bhkJ7",
        },
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m/0H/1",
            xpub: "xpub6ASuArnXKPbfEwhqN6e3mwBcDTgzisQN1wXN9BJcM47sSikHjJf3UFHKkNAWbWMiGj7Wf5uMash7SyYq527Hqck2AxYysAA7xmALppuCkwQ",
            xprv: "xprv9wTYmMFdV23N2TdNG573QoEsfRrWKQgWeibmLntzniatZvR9BmLnvSxqu53Kw1UmYPxLgboyZQaXwTCg8MSY3H2EU4pWcQDnRnrVA1xe8fs",
        },
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m/0H/1/2H",
            xpub: "xpub6D4BDPcP2GT577Vvch3R8wDkScZWzQzMMUm3PWbmWvVJrZwQY4VUNgqFJPMM3No2dFDFGTsxxpG5uJh7n7epu4trkrX7x7DogT5Uv6fcLW5",
            xprv: "xprv9z4pot5VBttmtdRTWfWQmoH1taj2axGVzFqSb8C9xaxKymcFzXBDptWmT7FwuEzG3ryjH4ktypQSAewRiNMjANTtpgP4mLTj34bhnZX7UiM",
        },
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m/0H/1/2H/2",
            xpub: "xpub6FHa3pjLCk84BayeJxFW2SP4XRrFd1JYnxeLeU8EqN3vDfZmbqBqaGJAyiLjTAwm6ZLRQUMv1ZACTj37sR62cfN7fe5JnJ7dh8zL4fiyLHV",
            xprv: "xprvA2JDeKCSNNZky6uBCviVfJSKyQ1mDYahRjijr5idH2WwLsEd4Hsb2Tyh8RfQMuPh7f7RtyzTtdrbdqqsunu5Mm3wDvUAKRHSC34sJ7in334",
        },
        Case {
            seed: "000102030405060708090a0b0c0d0e0f",
            path: "m/0H/1/2H/2/1000000000",
            xpub: "xpub6H1LXWLaKsWFhvm6RVpEL9P4KfRZSW7abD2ttkWP3SSQvnyA8FSVqNTEcYFgJS2UaFcxupHiYkro49S8yGasTvXEYBVPamhGW6cFJodrTHy",
            xprv: "xprvA41z7zogVVwxVSgdKUHDy1SKmdb533PjDz7J6N6mV6uS3ze1ai8FHa8kmHScGpWmj4WggLyQjgPie1rFSruoUihUZREPSL39UNdE3BBDu76",
        },
    ];

    run_cases_for_all_backends(&cases);
}

#[test]
fn test_vector_2() {
    let cases = [
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m",
            xpub: "xpub661MyMwAqRbcFW31YEwpkMuc5THy2PSt5bDMsktWQcFF8syAmRUapSCGu8ED9W6oDMSgv6Zz8idoc4a6mr8BDzTJY47LJhkJ8UB7WEGuduB",
            xprv: "xprv9s21ZrQH143K31xYSDQpPDxsXRTUcvj2iNHm5NUtrGiGG5e2DtALGdso3pGz6ssrdK4PFmM8NSpSBHNqPqm55Qn3LqFtT2emdEXVYsCzC2U",
        },
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m/0",
            xpub: "xpub69H7F5d8KSRgmmdJg2KhpAK8SR3DjMwAdkxj3ZuxV27CprR9LgpeyGmXUbC6wb7ERfvrnKZjXoUmmDznezpbZb7ap6r1D3tgFxHmwMkQTPH",
            xprv: "xprv9vHkqa6EV4sPZHYqZznhT2NPtPCjKuDKGY38FBWLvgaDx45zo9WQRUT3dKYnjwih2yJD9mkrocEZXo1ex8G81dwSM1fwqWpWkeS3v86pgKt",
        },
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m/0/2147483647H",
            xpub: "xpub6ASAVgeehLbnwdqV6UKMHVzgqAG8Gr6riv3Fxxpj8ksbH9ebxaEyBLZ85ySDhKiLDBrQSARLq1uNRts8RuJiHjaDMBU4Zn9h8LZNnBC5y4a",
            xprv: "xprv9wSp6B7kry3Vj9m1zSnLvN3xH8RdsPP1Mh7fAaR7aRLcQMKTR2vidYEeEg2mUCTAwCd6vnxVrcjfy2kRgVsFawNzmjuHc2YmYRmagcEPdU9",
        },
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m/0/2147483647H/1",
            xpub: "xpub6DF8uhdarytz3FWdA8TvFSvvAh8dP3283MY7p2V4SeE2wyWmG5mg5EwVvmdMVCQcoNJxGoWaU9DCWh89LojfZ537wTfunKau47EL2dhHKon",
            xprv: "xprv9zFnWC6h2cLgpmSA46vutJzBcfJ8yaJGg8cX1e5StJh45BBciYTRXSd25UEPVuesF9yog62tGAQtHjXajPPdbRCHuWS6T8XA2ECKADdw4Ef",
        },
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m/0/2147483647H/1/2147483646H",
            xpub: "xpub6ERApfZwUNrhLCkDtcHTcxd75RbzS1ed54G1LkBUHQVHQKqhMkhgbmJbZRkrgZw4koxb5JaHWkY4ALHY2grBGRjaDMzQLcgJvLJuZZvRcEL",
            xprv: "xprvA1RpRA33e1JQ7ifknakTFpgNXPmW2YvmhqLQYMmrj4xJXXWYpDPS3xz7iAxn8L39njGVyuoseXzU6rcxFLJ8HFsTjSyQbLYnMpCqE2VbFWc",
        },
        Case {
            seed: "fffcf9f6f3f0edeae7e4e1dedbd8d5d2cfccc9c6c3c0bdbab7b4b1aeaba8a5a29f9c999693908d8a8784817e7b7875726f6c696663605d5a5754514e4b484542",
            path: "m/0/2147483647H/1/2147483646H/2",
            xpub: "xpub6FnCn6nSzZAw5Tw7cgR9bi15UV96gLZhjDstkXXxvCLsUXBGXPdSnLFbdpq8p9HmGsApME5hQTZ3emM2rnY5agb9rXpVGyy3bdW6EEgAtqt",
            xprv: "xprvA2nrNbFZABcdryreWet9Ea4LvTJcGsqrMzxHx98MMrotbir7yrKCEXw7nadnHM8Dq38EGfSh6dqA9QWTyefMLEcBYJUuekgW4BYPJcr9E7j",
        },
    ];

    run_cases_for_all_backends(&cases);
}

#[test]
fn test_vector_3() {
    let cases = [
        Case {
            seed: "4b381541583be4423346c643850da4b320e46a87ae3d2a4e6da11eba819cd4acba45d239319ac14f863b8d5ab5a0d0c64d2e8a1e7d1457df2e5a3c51c73235be",
            path: "m",
            xpub: "xpub661MyMwAqRbcEZVB4dScxMAdx6d4nFc9nvyvH3v4gJL378CSRZiYmhRoP7mBy6gSPSCYk6SzXPTf3ND1cZAceL7SfJ1Z3GC8vBgp2epUt13",
            xprv: "xprv9s21ZrQH143K25QhxbucbDDuQ4naNntJRi4KUfWT7xo4EKsHt2QJDu7KXp1A3u7Bi1j8ph3EGsZ9Xvz9dGuVrtHHs7pXeTzjuxBrCmmhgC6",
        },
        Case {
            seed: "4b381541583be4423346c643850da4b320e46a87ae3d2a4e6da11eba819cd4acba45d239319ac14f863b8d5ab5a0d0c64d2e8a1e7d1457df2e5a3c51c73235be",
            path: "m/0H",
            xpub: "xpub68NZiKmJWnxxS6aaHmn81bvJeTESw724CRDs6HbuccFQN9Ku14VQrADWgqbhhTHBaohPX4CjNLf9fq9MYo6oDaPPLPxSb7gwQN3ih19Zm4Y",
            xprv: "xprv9uPDJpEQgRQfDcW7BkF7eTya6RPxXeJCqCJGHuCJ4GiRVLzkTXBAJMu2qaMWPrS7AANYqdq6vcBcBUdJCVVFceUvJFjaPdGZ2y9WACViL4L",
        },
    ];

    run_cases_for_all_backends(&cases);
}

#[test]
fn test_vector_4() {
    let cases = [
        Case {
            seed: "3ddd5602285899a946114506157c7997e5444528f3003f6134712147db19b678",
            path: "m",
            xpub: "xpub661MyMwAqRbcGczjuMoRm6dXaLDEhW1u34gKenbeYqAix21mdUKJyuyu5F1rzYGVxyL6tmgBUAEPrEz92mBXjByMRiJdba9wpnN37RLLAXa",
            xprv: "xprv9s21ZrQH143K48vGoLGRPxgo2JNkJ3J3fqkirQC2zVdk5Dgd5w14S7fRDyHH4dWNHUgkvsvNDCkvAwcSHNAQwhwgNMgZhLtQC63zxwhQmRv",
        },
        Case {
            seed: "3ddd5602285899a946114506157c7997e5444528f3003f6134712147db19b678",
            path: "m/0H",
            xpub: "xpub69AUMk3qDBi3uW1sXgjCmVjJ2G6WQoYSnNHyzkmdCHEhSZ4tBok37xfFEqHd2AddP56Tqp4o56AePAgCjYdvpW2PU2jbUPFKsav5ut6Ch1m",
            xprv: "xprv9vB7xEWwNp9kh1wQRfCCQMnZUEG21LpbR9NPCNN1dwhiZkjjeGRnaALmPXCX7SgjFTiCTT6bXes17boXtjq3xLpcDjzEuGLQBM5ohqkao9G",
        },
        Case {
            seed: "3ddd5602285899a946114506157c7997e5444528f3003f6134712147db19b678",
            path: "m/0H/1H",
            xpub: "xpub6BJA1jSqiukeaesWfxe6sNK9CCGaujFFSJLomWHprUL9DePQ4JDkM5d88n49sMGJxrhpjazuXYWdMf17C9T5XnxkopaeS7jGk1GyyVziaMt",
            xprv: "xprv9xJocDuwtYCMNAo3Zw76WENQeAS6WGXQ55RCy7tDJ8oALr4FWkuVoHJeHVAcAqiZLE7Je3vZJHxspZdFHfnBEjHqU5hG1Jaj32dVoS6XLT1",
        },
    ];

    run_cases_for_all_backends(&cases);
}

fn assert_invalid_xpub<B: Secp256k1Backend>(keys: &[&str]) {
    for &key in keys {
        assert!(ExtendedPublicKey::<Curve<B>>::decode(key).is_err());
    }
}

fn assert_invalid_xprv<B: Secp256k1Backend>(keys: &[&str]) {
    for &key in keys {
        assert!(ExtendedPrivateKey::<Curve<B>>::decode(key).is_err());
    }
}

fn assert_invalid_case_for_all_backends(xpub_keys: &[&str], xprv_keys: &[&str]) {
    #[cfg(feature = "k256")]
    {
        assert_invalid_xpub::<K256Backend>(xpub_keys);
        assert_invalid_xprv::<K256Backend>(xprv_keys);
    }
    #[cfg(feature = "secp256k1")]
    {
        assert_invalid_xpub::<Secp256k1FfiBackend>(xpub_keys);
        assert_invalid_xprv::<Secp256k1FfiBackend>(xprv_keys);
    }
}

#[test]
fn test_vector_5_invalid_extended_keys() {
    let invalid_xpub = [
        // pubkey version / prvkey mismatch
        "xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6LBpB85b3D2yc8sfvZU521AAwdZafEz7mnzBBsz4wKY5fTtTQBm",
        // invalid pubkey prefix 04
        "xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6Txnt3siSujt9RCVYsx4qHZGc62TG4McvMGcAUjeuwZdduYEvFn",
        // invalid pubkey prefix 01
        "xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6N8ZMMXctdiCjxTNq964yKkwrkBJJwpzZS4HS2fxvyYUA4q2Xe4",
        // zero depth with non-zero parent fingerprint
        "xpub661no6RGEX3uJkY4bNnPcw4URcQTrSibUZ4NqJEw5eBkv7ovTwgiT91XX27VbEXGENhYRCf7hyEbWrR3FewATdCEebj6znwMfQkhRYHRLpJ",
        // zero depth with non-zero index
        "xpub661MyMwAuDcm6CRQ5N4qiHKrJ39Xe1R1NyfouMKTTWcguwVcfrZJaNvhpebzGerh7gucBvzEQWRugZDuDXjNDRmXzSZe4c7mnTK97pTvGS8",
        // unknown extended key version
        "DMwo58pR1QLEFihHiXPVykYB6fJmsTeHvyTp7hRThAtCX8CvYzgPcn8XnmdfHGMQzT7ayAmfo4z3gY5KfbrZWZ6St24UVf2Qgo6oujFktLHdHY4",
        // invalid pubkey 020000000000000000000000000000000000000000000000000000000000000007
        "xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6Q5JXayek4PRsn35jii4veMimro1xefsM58PgBMrvdYre8QyULY",
    ];

    let invalid_xprv = [
        // prvkey version / pubkey mismatch
        "xprv9s21ZrQH143K24Mfq5zL5MhWK9hUhhGbd45hLXo2Pq2oqzMMo63oStZzFGTQQD3dC4H2D5GBj7vWvSQaaBv5cxi9gafk7NF3pnBju6dwKvH",
        // invalid prvkey prefix 04
        "xprv9s21ZrQH143K24Mfq5zL5MhWK9hUhhGbd45hLXo2Pq2oqzMMo63oStZzFGpWnsj83BHtEy5Zt8CcDr1UiRXuWCmTQLxEK9vbz5gPstX92JQ",
        // invalid prvkey prefix 01
        "xprv9s21ZrQH143K24Mfq5zL5MhWK9hUhhGbd45hLXo2Pq2oqzMMo63oStZzFAzHGBP2UuGCqWLTAPLcMtD9y5gkZ6Eq3Rjuahrv17fEQ3Qen6J",
        // zero depth with non-zero parent fingerprint
        "xprv9s2SPatNQ9Vc6GTbVMFPFo7jsaZySyzk7L8n2uqKXJen3KUmvQNTuLh3fhZMBoG3G4ZW1N2kZuHEPY53qmbZzCHshoQnNf4GvELZfqTUrcv",
        // zero depth with non-zero index
        "xprv9s21ZrQH4r4TsiLvyLXqM9P7k1K3EYhA1kkD6xuquB5i39AU8KF42acDyL3qsDbU9NmZn6MsGSUYZEsuoePmjzsB3eFKSUEh3Gu1N3cqVUN",
        // unknown extended key version
        "DMwo58pR1QLEFihHiXPVykYB6fJmsTeHvyTp7hRThAtCX8CvYzgPcn8XnmdfHPmHJiEDXkTiJTVV9rHEBUem2mwVbbNfvT2MTcAqj3nesx8uBf9",
        // private key 0 not in 1..n-1
        "xprv9s21ZrQH143K24Mfq5zL5MhWK9hUhhGbd45hLXo2Pq2oqzMMo63oStZzF93Y5wvzdUayhgkkFoicQZcP3y52uPPxFnfoLZB21Teqt1VvEHx",
        // private key n not in 1..n-1
        "xprv9s21ZrQH143K24Mfq5zL5MhWK9hUhhGbd45hLXo2Pq2oqzMMo63oStZzFAzHGBP2UuGCqWLTAPLcMtD5SDKr24z3aiUvKr9bJpdrcLg1y3G",
        // invalid checksum
        "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHL",
    ];

    assert_invalid_case_for_all_backends(&invalid_xpub, &invalid_xprv);
}

fn assert_derive_path_matches_derive_child<B: Secp256k1Backend>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();

    for path_str in ["m", "m/0'", "m/0", "m/84'/0'/0'", "m/0'/1/2'/2/1000000000", "m/0/1/2"] {
        let path = path_str.parse::<DerivationPath>().unwrap();
        let via_path = master.derive_path(&path).unwrap();

        let mut via_steps = master.clone();
        for &child in path.children() {
            via_steps = via_steps.derive_child(child).unwrap();
        }

        assert_eq!(via_path.depth(), via_steps.depth());
        assert_eq!(via_path.child_number(), via_steps.child_number());
        assert_eq!(via_path.parent_fingerprint(), via_steps.parent_fingerprint());
        assert_eq!(via_path.chain_code(), via_steps.chain_code());
        assert_eq!(via_path.to_bytes().as_ref(), via_steps.to_bytes().as_ref());
        assert_eq!(
            via_path.encode(Version::XPRV).unwrap(),
            via_steps.encode(Version::XPRV).unwrap(),
        );
    }
}

fn assert_public_derivation_matches_private<B: Secp256k1Backend>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();
    let account = master.derive_path(&"m/84'/0'/0'".parse().unwrap()).unwrap();
    let rel_path: DerivationPath = "0/1/2".parse().unwrap();

    let priv_child_pub = account.derive_path(&rel_path).unwrap().public_key();
    let pub_child = account.public_key().derive_path(&rel_path).unwrap();

    assert_eq!(pub_child.depth(), priv_child_pub.depth());
    assert_eq!(pub_child.child_number(), priv_child_pub.child_number());
    assert_eq!(pub_child.parent_fingerprint(), priv_child_pub.parent_fingerprint());
    assert_eq!(pub_child.chain_code(), priv_child_pub.chain_code());
    assert_eq!(pub_child.to_bytes(), priv_child_pub.to_bytes());
    assert_eq!(
        pub_child.encode(Version::XPUB).unwrap(),
        priv_child_pub.encode(Version::XPUB).unwrap(),
    );
}

fn assert_depth_overflow<B: Secp256k1Backend>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();
    let deep_path = DerivationPath::from(vec![ChildNumber::new(0, true).unwrap(); 255]);
    let depth_255 = master.derive_path(&deep_path).unwrap();
    assert_eq!(depth_255.depth(), 255);

    let err = depth_255.derive_child(ChildNumber::new(0, true).unwrap()).err().unwrap();
    assert_eq!(err.kind(), ErrorKind::InvalidDerivation);

    let pub_err = depth_255
        .public_key()
        .derive_child(ChildNumber::new(0, false).unwrap())
        .err()
        .unwrap();
    assert_eq!(pub_err.kind(), ErrorKind::InvalidDerivation);
}

fn assert_zero_tweak<B: Secp256k1Backend>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();
    let zero_tweak = [0u8; 32];
    let priv_bytes = master.to_bytes();

    let sk = <B::PrivateKey as CurvePrivateKey>::from_bytes(&priv_bytes).ok().unwrap();
    let sk_tweaked = sk.add_tweak(&zero_tweak).ok().unwrap();
    assert_eq!(CurvePrivateKey::to_bytes(&sk_tweaked), priv_bytes);

    let pk = sk.to_public();
    let pk_tweaked = pk.add_tweak(&zero_tweak).ok().unwrap();
    assert_eq!(CurvePublicKey::to_bytes(&pk_tweaked), CurvePublicKey::to_bytes(&pk));
}

fn assert_seed_length_bounds<B: Secp256k1Backend>() {
    for len in [0, 15, 65, 128] {
        let err = ExtendedPrivateKey::<Curve<B>>::new(&vec![0x42; len]).err().unwrap();
        assert_eq!(err.kind(), ErrorKind::InvalidSeed);
    }
    for len in [16, 32, 64] {
        assert!(ExtendedPrivateKey::<Curve<B>>::new(&vec![0x42; len]).is_ok());
    }
}

#[test]
fn test_derive_path_matches_derive_child() {
    #[cfg(feature = "k256")]
    assert_derive_path_matches_derive_child::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_derive_path_matches_derive_child::<Secp256k1FfiBackend>();
}

#[test]
fn test_public_derivation_matches_private() {
    #[cfg(feature = "k256")]
    assert_public_derivation_matches_private::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_public_derivation_matches_private::<Secp256k1FfiBackend>();
}

#[test]
fn test_depth_overflow() {
    #[cfg(feature = "k256")]
    assert_depth_overflow::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_depth_overflow::<Secp256k1FfiBackend>();
}

#[test]
fn test_zero_tweak() {
    #[cfg(feature = "k256")]
    assert_zero_tweak::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_zero_tweak::<Secp256k1FfiBackend>();
}

fn assert_fingerprint<B: Secp256k1Backend>() {
    let seed = const_hex::decode("000102030405060708090a0b0c0d0e0f").unwrap();
    let master = ExtendedPrivateKey::<Curve<B>>::new(&seed).unwrap();
    let child = master.derive_child(ChildNumber::new(0, true).unwrap()).unwrap();

    // BIP-0032 test vector 1 master fingerprint (parent fingerprint of m/0H).
    let master_fp = master.public_key().fingerprint();
    assert_eq!(master_fp, [0x34, 0x42, 0x19, 0x3e]);
    assert_eq!(child.parent_fingerprint(), master_fp);
    assert_eq!(child.public_key().parent_fingerprint(), master_fp);
}

#[test]
fn test_seed_length_bounds() {
    #[cfg(feature = "k256")]
    assert_seed_length_bounds::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_seed_length_bounds::<Secp256k1FfiBackend>();
}

#[test]
fn test_fingerprint() {
    #[cfg(feature = "k256")]
    assert_fingerprint::<K256Backend>();
    #[cfg(feature = "secp256k1")]
    assert_fingerprint::<Secp256k1FfiBackend>();
}
