use chaincore::crypto::{
    backends::ActiveCryptoBackend,
    crypto_backend::{CryptoBackend, CryptoKey},
};
use serde_json::Value;

use super::with_identity;

const TEMPLATE: &str = include_str!("../../../defaults/config.json");

#[test]
fn writes_the_node_identity_into_the_configuration() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let config: Value = serde_json::from_str(&with_identity(TEMPLATE, &key_pair)).unwrap();

    assert_eq!(
        config["node_identity"]["public"],
        hex::encode(key_pair.public_key.to_bytes())
    );
    assert_eq!(
        config["node_identity"]["private"],
        hex::encode(key_pair.private_key.to_bytes())
    );
}

#[test]
fn keeps_the_other_configuration_fields() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let config: Value = serde_json::from_str(&with_identity(TEMPLATE, &key_pair)).unwrap();

    assert_eq!(config["port"], 23101);
}
