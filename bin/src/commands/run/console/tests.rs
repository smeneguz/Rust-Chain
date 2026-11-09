use std::sync::Mutex;

use chaincore::{
    block::Block,
    blockchain::Blockchain,
    crypto::{
        backends::ActiveCryptoBackend,
        crypto_backend::{CryptoBackend, CryptoKey},
        KeyPair,
    },
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::execute;

fn create_funded_chain(owner: &KeyPair) -> Mutex<Blockchain> {
    Mutex::new(Blockchain::from_genesis(
        "test",
        Block::genesis(
            vec![Transaction::new(
                vec![],
                vec![TransactionOutput {
                    amount: 100,
                    recipient: owner.public_key.clone(),
                }],
            )],
            0,
            &owner.public_key,
            &owner.private_key,
        ),
    ))
}

#[test]
fn shows_the_balance_of_the_node() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert_eq!(execute("balance", &chain, &identity), "100");
}

#[test]
fn shows_the_balance_of_another_key() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);
    let line = format!("balance {}", hex::encode(other.public_key.to_bytes()));

    assert_eq!(execute(&line, &chain, &identity), "0");
}

#[test]
fn reports_an_invalid_key() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert!(execute("balance xyz", &chain, &identity).starts_with("Error:"));
}

#[test]
fn shows_the_usage_for_an_unknown_command() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert!(execute("unknown", &chain, &identity).starts_with("Available commands:"));
}
