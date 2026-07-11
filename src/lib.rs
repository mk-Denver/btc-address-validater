use std::fmt;
use std::str::FromStr;

use bitcoin::address::AddressData;
use bitcoin::{Address, Network};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressType {
    P2pkh,
    P2sh,
    SegwitV0,
    Taproot,
    SegwitFuture(u8),
    Unknown,
}

impl fmt::Display for AddressType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressType::P2pkh => write!(f, "Legacy (P2PKH)"),
            AddressType::P2sh => write!(f, "Nested SegWit / Script Hash (P2SH)"),
            AddressType::SegwitV0 => write!(f, "Native SegWit (v0)"),
            AddressType::Taproot => write!(f, "Taproot (v1 - P2TR)"),
            AddressType::SegwitFuture(v) => write!(f, "Future SegWit Version ({})", v),
            AddressType::Unknown => write!(f, "Unknown new Bitcoin address format"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkName {
    Mainnet,
    Testnet,
    Signet,
    Regtest,
}

impl NetworkName {
    pub fn to_bitcoin_network(self) -> Network {
        match self {
            NetworkName::Mainnet => Network::Bitcoin,
            NetworkName::Testnet => Network::Testnet,
            NetworkName::Signet => Network::Signet,
            NetworkName::Regtest => Network::Regtest,
        }
    }
}

impl FromStr for NetworkName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "mainnet" | "bitcoin" => Ok(NetworkName::Mainnet),
            "testnet" => Ok(NetworkName::Testnet),
            "signet" => Ok(NetworkName::Signet),
            "regtest" => Ok(NetworkName::Regtest),
            other => Err(format!(
                "invalid network: '{}'. Use mainnet, testnet, signet, or regtest",
                other
            )),
        }
    }
}

impl fmt::Display for NetworkName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetworkName::Mainnet => write!(f, "mainnet"),
            NetworkName::Testnet => write!(f, "testnet"),
            NetworkName::Signet => write!(f, "signet"),
            NetworkName::Regtest => write!(f, "regtest"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    ParseFailed(String),
    NetworkMismatch { expected: Network },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::ParseFailed(reason) => {
                write!(f, "Failed to decode address string: {}", reason)
            }
            ValidationError::NetworkMismatch { expected } => {
                write!(f, "Address does not match the {:?} network", expected)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ValidationResult {
    pub address_type: AddressType,
    pub network: Network,
}

pub fn validate(address: &str, network: NetworkName) -> Result<ValidationResult, ValidationError> {
    let target_network = network.to_bitcoin_network();

    let unchecked =
        Address::from_str(address).map_err(|e| ValidationError::ParseFailed(e.to_string()))?;

    let checked = unchecked
        .require_network(target_network)
        .map_err(|_| ValidationError::NetworkMismatch {
            expected: target_network,
        })?;

    let address_type = classify_address(&checked.to_address_data());

    Ok(ValidationResult {
        address_type,
        network: target_network,
    })
}

fn classify_address(data: &AddressData) -> AddressType {
    match data {
        AddressData::P2pkh { .. } => AddressType::P2pkh,
        AddressData::P2sh { .. } => AddressType::P2sh,
        AddressData::Segwit { witness_program } => {
            let version = witness_program.version().to_num();
            match version {
                0 => AddressType::SegwitV0,
                1 => AddressType::Taproot,
                v => AddressType::SegwitFuture(v),
            }
        }
        _ => AddressType::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::key::UntweakedPublicKey;
    use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
    use bitcoin::{CompressedPublicKey, ScriptBuf};

    fn make_secp() -> Secp256k1<bitcoin::secp256k1::All> {
        Secp256k1::new()
    }

    fn make_keypair(secp: &Secp256k1<bitcoin::secp256k1::All>) -> (SecretKey, PublicKey) {
        use bitcoin::secp256k1::rand::thread_rng;
        secp.generate_keypair(&mut thread_rng())
    }

    fn make_compressed_pk(secp: &Secp256k1<bitcoin::secp256k1::All>) -> CompressedPublicKey {
        let (_, pk) = make_keypair(secp);
        CompressedPublicKey(pk)
    }

    #[test]
    fn valid_p2pkh_mainnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2pkh(pk.pubkey_hash(), Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2pkh);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn valid_p2pkh_testnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2pkh(pk.pubkey_hash(), Network::Testnet);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Testnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2pkh);
        assert_eq!(r.network, Network::Testnet);
    }

    #[test]
    fn valid_p2sh_mainnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2shwpkh(&pk, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2sh);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn valid_segwit_v0_mainnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2wpkh(&pk, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn valid_segwit_v0_testnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2wpkh(&pk, Network::Testnet);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Testnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
        assert_eq!(r.network, Network::Testnet);
    }

    #[test]
    fn valid_segwit_v0_signet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2wpkh(&pk, Network::Signet);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Signet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
        assert_eq!(r.network, Network::Signet);
    }

    #[test]
    fn valid_segwit_v0_regtest() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2wpkh(&pk, Network::Regtest);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Regtest);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
        assert_eq!(r.network, Network::Regtest);
    }

    #[test]
    fn valid_taproot_mainnet() {
        let secp = make_secp();
        let (_, pk) = make_keypair(&secp);
        let internal_key: UntweakedPublicKey = pk.into();
        let addr = Address::p2tr(&secp, internal_key, None, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::Taproot);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn valid_taproot_testnet() {
        let secp = make_secp();
        let (_, pk) = make_keypair(&secp);
        let internal_key: UntweakedPublicKey = pk.into();
        let addr = Address::p2tr(&secp, internal_key, None, Network::Testnet);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Testnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::Taproot);
        assert_eq!(r.network, Network::Testnet);
    }

    #[test]
    fn invalid_address_format() {
        let result = validate("not_a_valid_address", NetworkName::Mainnet);
        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::ParseFailed(_) => {}
            other => panic!("expected ParseFailed, got {:?}", other),
        }
    }

    #[test]
    fn network_mismatch_p2pkh() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2pkh(pk.pubkey_hash(), Network::Testnet);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::NetworkMismatch {
                expected: Network::Bitcoin
            }
        );
    }

    #[test]
    fn network_mismatch_segwit() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let addr = Address::p2wpkh(&pk, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Testnet);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            ValidationError::NetworkMismatch {
                expected: Network::Testnet
            }
        );
    }

    #[test]
    fn network_name_from_str_mainnet() {
        assert_eq!("mainnet".parse::<NetworkName>(), Ok(NetworkName::Mainnet));
        assert_eq!("Bitcoin".parse::<NetworkName>(), Ok(NetworkName::Mainnet));
        assert_eq!("MAINNET".parse::<NetworkName>(), Ok(NetworkName::Mainnet));
    }

    #[test]
    fn network_name_from_str_testnet() {
        assert_eq!("testnet".parse::<NetworkName>(), Ok(NetworkName::Testnet));
    }

    #[test]
    fn network_name_from_str_signet() {
        assert_eq!("signet".parse::<NetworkName>(), Ok(NetworkName::Signet));
    }

    #[test]
    fn network_name_from_str_regtest() {
        assert_eq!("regtest".parse::<NetworkName>(), Ok(NetworkName::Regtest));
    }

    #[test]
    fn network_name_from_str_invalid() {
        assert!("invalid".parse::<NetworkName>().is_err());
    }

    #[test]
    fn network_name_to_bitcoin_network() {
        assert_eq!(NetworkName::Mainnet.to_bitcoin_network(), Network::Bitcoin);
        assert_eq!(NetworkName::Testnet.to_bitcoin_network(), Network::Testnet);
        assert_eq!(NetworkName::Signet.to_bitcoin_network(), Network::Signet);
        assert_eq!(NetworkName::Regtest.to_bitcoin_network(), Network::Regtest);
    }

    #[test]
    fn address_type_display() {
        assert_eq!(AddressType::P2pkh.to_string(), "Legacy (P2PKH)");
        assert_eq!(AddressType::P2sh.to_string(), "Nested SegWit / Script Hash (P2SH)");
        assert_eq!(AddressType::SegwitV0.to_string(), "Native SegWit (v0)");
        assert_eq!(AddressType::Taproot.to_string(), "Taproot (v1 - P2TR)");
        assert_eq!(AddressType::SegwitFuture(5).to_string(), "Future SegWit Version (5)");
        assert_eq!(AddressType::Unknown.to_string(), "Unknown new Bitcoin address format");
    }

    #[test]
    fn network_name_display() {
        assert_eq!(NetworkName::Mainnet.to_string(), "mainnet");
        assert_eq!(NetworkName::Testnet.to_string(), "testnet");
        assert_eq!(NetworkName::Signet.to_string(), "signet");
        assert_eq!(NetworkName::Regtest.to_string(), "regtest");
    }

    #[test]
    fn validation_error_display() {
        let parse_err = ValidationError::ParseFailed("bad format".to_string());
        assert!(parse_err.to_string().contains("bad format"));

        let mismatch_err = ValidationError::NetworkMismatch {
            expected: Network::Bitcoin,
        };
        assert!(mismatch_err.to_string().contains("Bitcoin"));
    }

    #[test]
    fn empty_address() {
        let result = validate("", NetworkName::Mainnet);
        assert!(result.is_err());
    }

    #[test]
    fn valid_p2wsh_mainnet() {
        let secp = make_secp();
        let pk = make_compressed_pk(&secp);
        let wph = pk.wpubkey_hash();
        let script = ScriptBuf::builder()
            .push_int(0)
            .push_slice(wph)
            .into_script();
        let addr = Address::p2wsh(&script, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn p2sh_from_script_hash() {
        use bitcoin::hashes::Hash;
        use bitcoin::ScriptHash;
        let hash_bytes = [0xaa; 20];
        let script_hash = ScriptHash::from_byte_array(hash_bytes);
        let addr = Address::p2sh_from_hash(script_hash, Network::Bitcoin);
        let addr_str = addr.to_string();
        let result = validate(&addr_str, NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2sh);
    }

    #[test]
    fn well_known_mainnet_p2pkh() {
        let result = validate("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", NetworkName::Mainnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2pkh);
        assert_eq!(r.network, Network::Bitcoin);
    }

    #[test]
    fn well_known_mainnet_segwit() {
        let result = validate(
            "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq",
            NetworkName::Mainnet,
        );
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::SegwitV0);
    }

    #[test]
    fn well_known_testnet_p2pkh() {
        let result = validate("mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn", NetworkName::Testnet);
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.address_type, AddressType::P2pkh);
    }
}
