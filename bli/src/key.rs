use anyhow::{Result, anyhow, ensure};
use bip0032::{
    ChildNumber, DerivationPath, ExtendedKeyPayload, ExtendedPrivateKey, ExtendedPublicKey,
    KnownVersion, Version,
    curve::secp256k1::{K256Backend, Secp256k1Curve},
};
use clap::ValueEnum;
use serde::Serialize;
use zeroize::Zeroizing;

type Curve = Secp256k1Curve<K256Backend>;
type PrivateKey = ExtendedPrivateKey<Curve>;
type PublicKey = ExtendedPublicKey<Curve>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    Mainnet,
    Testnet,
}

impl Network {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mainnet => "mainnet",
            Self::Testnet => "testnet",
        }
    }
}

// Keep the input version alongside the typed key: the library's typed keys do not retain it.
pub enum Key {
    Private(PrivateKey, Version),
    Public(PublicKey, Version),
}

impl Key {
    pub fn parse(input: &str) -> Result<Self> {
        let payload = input
            .parse::<ExtendedKeyPayload>()
            .map_err(|_| anyhow!("invalid extended key encoding, checksum, or metadata"))?;
        let version = payload.version();
        if version.is_private() {
            PrivateKey::try_from(payload)
                .map(|key| Self::Private(key, version))
                .map_err(|_| anyhow!("invalid extended private key data"))
        } else {
            PublicKey::try_from(payload)
                .map(|key| Self::Public(key, version))
                .map_err(|_| anyhow!("invalid extended public key data"))
        }
    }

    pub fn from_seed(seed: &[u8], network: Network) -> Result<Self> {
        ensure!(
            (16..=64).contains(&seed.len()),
            "seed must contain 16 to 64 bytes (32 to 128 hex digits)"
        );
        let version = match network {
            Network::Mainnet => Version::XPRV,
            Network::Testnet => Version::TPRV,
        };
        PrivateKey::new(seed)
            .map(|key| Self::Private(key, version))
            .map_err(|_| anyhow!("could not derive a master key from the seed"))
    }

    pub fn derive(&self, path: &DerivationPath, absolute: bool) -> Result<Self> {
        ensure!(
            !absolute || self.depth() == 0,
            "absolute paths require a master key; use a relative path for this key"
        );
        ensure!(
            usize::from(self.depth()) + path.children().len() <= usize::from(u8::MAX),
            "derivation would exceed the maximum extended key depth of 255"
        );
        match self {
            Self::Private(key, version) => key
                .derive_path(path)
                .map(|key| Self::Private(key, *version))
                .map_err(|_| anyhow!("private child key derivation failed")),
            Self::Public(key, version) => {
                ensure!(
                    !path.children().iter().any(|child| child.is_hardened()),
                    "cannot derive a hardened child from an extended public key"
                );
                key.derive_path(path)
                    .map(|key| Self::Public(key, *version))
                    .map_err(|_| anyhow!("public child key derivation failed"))
            },
        }
    }

    pub fn version(&self) -> Version {
        match self {
            Self::Private(_, version) | Self::Public(_, version) => *version,
        }
    }

    pub fn depth(&self) -> u8 {
        match self {
            Self::Private(key, _) => key.depth(),
            Self::Public(key, _) => key.depth(),
        }
    }

    pub fn child_number(&self) -> ChildNumber {
        match self {
            Self::Private(key, _) => key.child_number(),
            Self::Public(key, _) => key.child_number(),
        }
    }

    pub fn parent_fingerprint(&self) -> [u8; 4] {
        match self {
            Self::Private(key, _) => key.parent_fingerprint(),
            Self::Public(key, _) => key.parent_fingerprint(),
        }
    }

    pub fn encode(&self) -> Result<EncodedKeys> {
        match self {
            Self::Private(key, version) => {
                let public_version = version_info(*version)
                    .ok_or_else(|| {
                        anyhow!("cannot determine the public version for this private key version")
                    })?
                    .public;

                let private = key
                    .encode_with(*version)
                    .map_err(|_| anyhow!("could not encode the private key"))?;
                let public = key
                    .public_key()
                    .encode_with(public_version)
                    .map_err(|_| anyhow!("could not encode the public key"))?;

                Ok(EncodedKeys {
                    private: Some(Zeroizing::new(private.to_string())),
                    public: public.to_string(),
                })
            },
            Self::Public(key, version) => {
                let public = key
                    .encode_with(*version)
                    .map_err(|_| anyhow!("could not encode the public key"))?;
                Ok(EncodedKeys { private: None, public: public.to_string() })
            },
        }
    }
}

pub struct EncodedKeys {
    pub private: Option<Zeroizing<String>>,
    pub public: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VersionInfo {
    pub name: &'static str,
    pub network: Network,
    pub public: Version,
}

pub fn version_info(version: Version) -> Option<VersionInfo> {
    use Network::{Mainnet, Testnet};

    let (name, network, public) = match version.into_known_version()? {
        KnownVersion::Xprv => ("xprv", Mainnet, Version::XPUB),
        KnownVersion::Xpub => ("xpub", Mainnet, Version::XPUB),
        KnownVersion::Tprv => ("tprv", Testnet, Version::TPUB),
        KnownVersion::Tpub => ("tpub", Testnet, Version::TPUB),
        KnownVersion::Yprv => ("yprv", Mainnet, Version::YPUB),
        KnownVersion::Ypub => ("ypub", Mainnet, Version::YPUB),
        KnownVersion::YprvShWsh => ("Yprv", Mainnet, Version::YPUB_SHWSH),
        KnownVersion::YpubShWsh => ("Ypub", Mainnet, Version::YPUB_SHWSH),
        KnownVersion::Uprv => ("uprv", Testnet, Version::UPUB),
        KnownVersion::Upub => ("upub", Testnet, Version::UPUB),
        KnownVersion::UprvShWsh => ("Uprv", Testnet, Version::UPUB_SHWSH),
        KnownVersion::UpubShWsh => ("Upub", Testnet, Version::UPUB_SHWSH),
        KnownVersion::Zprv => ("zprv", Mainnet, Version::ZPUB),
        KnownVersion::Zpub => ("zpub", Mainnet, Version::ZPUB),
        KnownVersion::ZprvWsh => ("Zprv", Mainnet, Version::ZPUB_WSH),
        KnownVersion::ZpubWsh => ("Zpub", Mainnet, Version::ZPUB_WSH),
        KnownVersion::Vprv => ("vprv", Testnet, Version::VPUB),
        KnownVersion::Vpub => ("vpub", Testnet, Version::VPUB),
        KnownVersion::VprvWsh => ("Vprv", Testnet, Version::VPUB_WSH),
        KnownVersion::VpubWsh => ("Vpub", Testnet, Version::VPUB_WSH),
        _ => return None,
    };
    Some(VersionInfo { name, network, public })
}

#[cfg(test)]
mod tests {
    use bip0032::Version;

    use super::{Network, version_info};

    #[test]
    fn known_versions_have_consistent_public_pairs() {
        let pairs = [
            (Version::XPRV, Version::XPUB, "xprv", "xpub", Network::Mainnet),
            (Version::TPRV, Version::TPUB, "tprv", "tpub", Network::Testnet),
            (Version::YPRV, Version::YPUB, "yprv", "ypub", Network::Mainnet),
            (Version::YPRV_SHWSH, Version::YPUB_SHWSH, "Yprv", "Ypub", Network::Mainnet),
            (Version::UPRV, Version::UPUB, "uprv", "upub", Network::Testnet),
            (Version::UPRV_SHWSH, Version::UPUB_SHWSH, "Uprv", "Upub", Network::Testnet),
            (Version::ZPRV, Version::ZPUB, "zprv", "zpub", Network::Mainnet),
            (Version::ZPRV_WSH, Version::ZPUB_WSH, "Zprv", "Zpub", Network::Mainnet),
            (Version::VPRV, Version::VPUB, "vprv", "vpub", Network::Testnet),
            (Version::VPRV_WSH, Version::VPUB_WSH, "Vprv", "Vpub", Network::Testnet),
        ];

        for (private, public, private_name, public_name, network) in pairs {
            let private_info = version_info(private).expect("private version should be known");
            assert_eq!(private_info.name, private_name);
            assert_eq!(private_info.network, network);
            assert_eq!(private_info.public, public);

            let public_info = version_info(public).expect("public version should be known");
            assert_eq!(public_info.name, public_name);
            assert_eq!(public_info.network, network);
            assert_eq!(public_info.public, public);
        }

        assert!(version_info(Version::private(0x1234_5678)).is_none());
        assert!(version_info(Version::public(0x1234_5679)).is_none());
    }
}
