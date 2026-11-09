use chaincore::crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend};

use crate::commands::create_config::with_identity;

use super::config::{parse_public_key, Config};

const TEMPLATE: &str = include_str!("../../defaults/config.json");

#[test]
fn loads_the_identity_written_by_create_config() {
    let original = ActiveCryptoBackend::generate_keypair();

    let config: Config = serde_json::from_str(&with_identity(TEMPLATE, &original)).unwrap();
    let loaded = config.node_identity.key_pair().unwrap();

    assert_eq!(loaded.public_key, original.public_key);

    let signature = ActiveCryptoBackend::sign(b"message", &loaded.private_key);

    assert!(ActiveCryptoBackend::verify(
        b"message",
        &signature,
        &original.public_key
    ));
}

#[test]
fn rejects_a_key_of_the_wrong_length() {
    assert!(parse_public_key("abcd").is_err());
}

#[test]
fn rejects_a_key_that_is_not_hex() {
    assert!(parse_public_key("not-hex").is_err());
}
