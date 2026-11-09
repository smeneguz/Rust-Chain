use std::{error::Error, fs::read_to_string};

use chaincore::crypto::{crypto_backend::CryptoKey, KeyPair, PrivateKey, PublicKey};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NodeIdentity {
    pub public: String,
    pub private: String,
}

impl NodeIdentity {
    pub fn key_pair(&self) -> Result<KeyPair, Box<dyn Error>> {
        Ok(KeyPair {
            public_key: parse_public_key(&self.public)?,
            private_key: parse_private_key(&self.private)?,
        })
    }
}

pub fn parse_public_key(value: &str) -> Result<PublicKey, Box<dyn Error>> {
    let bytes: <PublicKey as CryptoKey>::Bytes = hex::decode(value)?
        .try_into()
        .map_err(|_| "Invalid public key length")?;

    Ok(PublicKey::from_bytes(&bytes))
}

fn parse_private_key(value: &str) -> Result<PrivateKey, Box<dyn Error>> {
    let bytes: <PrivateKey as CryptoKey>::Bytes = hex::decode(value)?
        .try_into()
        .map_err(|_| "Invalid private key length")?;

    Ok(PrivateKey::from_bytes(&bytes))
}

fn mining_enabled() -> bool {
    true
}

#[derive(Deserialize)]
pub struct Config {
    pub port: u16,
    pub host: String,
    pub nodes: Vec<String>,
    #[serde(default = "mining_enabled")]
    pub mining: bool,
    pub node_identity: NodeIdentity,
}

impl Config {
    pub fn from_file(filename: &str) -> Result<Config, Box<dyn Error>> {
        let content = read_to_string(&filename)?;

        let config: Config = serde_json::from_str(&content)?;

        Ok(config)
    }
}
