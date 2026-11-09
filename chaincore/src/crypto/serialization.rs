use serde::{de::Error, Deserialize, Deserializer, Serializer};

use crate::crypto::{
    crypto_backend::{CryptoKey, CryptoSignature},
    crypto_hasher::CryptoHash,
    Hash, PublicKey, Signature,
};

fn decode_hex<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    let value = String::deserialize(deserializer)?;

    hex::decode(value).map_err(Error::custom)
}

pub mod hex_hash {
    use super::*;

    pub fn serialize<S: Serializer>(value: &Hash, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(value.as_bytes()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Hash, D::Error> {
        Hash::from_bytes(&decode_hex(deserializer)?).ok_or(Error::custom("Invalid hash length"))
    }
}

pub mod hex_public_key {
    use super::*;

    pub fn serialize<S: Serializer>(value: &PublicKey, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(value.to_bytes()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PublicKey, D::Error> {
        let bytes: <PublicKey as CryptoKey>::Bytes = decode_hex(deserializer)?
            .try_into()
            .map_err(|_| Error::custom("Invalid public key length"))?;

        Ok(PublicKey::from_bytes(&bytes))
    }
}

pub mod hex_signature {
    use super::*;

    pub fn serialize<S: Serializer>(value: &Signature, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(value.to_bytes()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Signature, D::Error> {
        let bytes: <Signature as CryptoSignature>::Bytes = decode_hex(deserializer)?
            .try_into()
            .map_err(|_| Error::custom("Invalid signature length"))?;

        Signature::from_bytes(&bytes).ok_or(Error::custom("Invalid signature"))
    }
}
