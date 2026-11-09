use std::sync::{
    mpsc::{self, Sender},
    Mutex,
};

use chaincore::{
    block::Block,
    blockchain::Blockchain,
    crypto::{
        backends::ActiveCryptoBackend,
        crypto_backend::{CryptoBackend, CryptoKey},
        KeyPair,
    },
    network::PaymentQuery,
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

fn queries() -> Sender<PaymentQuery> {
    mpsc::channel().0
}

#[test]
fn shows_the_balance_of_the_node() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert_eq!(execute("balance", &chain, &identity, &queries()), "100");
}

#[test]
fn shows_the_balance_of_another_key() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);
    let line = format!("balance {}", hex::encode(other.public_key.to_bytes()));

    assert_eq!(execute(&line, &chain, &identity, &queries()), "0");
}

#[test]
fn reports_an_invalid_key() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert!(execute("balance xyz", &chain, &identity, &queries()).starts_with("Error:"));
}

#[test]
fn shows_the_usage_for_an_unknown_command() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert!(execute("unknown", &chain, &identity, &queries()).starts_with("Available commands:"));
}

#[test]
fn adds_a_transfer_to_the_mempool() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);
    let line = format!("send {} 30 5", hex::encode(other.public_key.to_bytes()));

    assert!(execute(&line, &chain, &identity, &queries()).ends_with("added to the mempool"));
    assert_eq!(chain.lock().unwrap().get_mempool_length(), 1);
}

#[test]
fn reports_insufficient_funds() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);
    let line = format!("send {} 500 5", hex::encode(other.public_key.to_bytes()));

    assert!(execute(&line, &chain, &identity, &queries()).contains("insufficient funds"));
    assert_eq!(chain.lock().unwrap().get_mempool_length(), 0);
}

#[test]
fn reports_an_invalid_amount() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);
    let line = format!("send {} many 5", hex::encode(other.public_key.to_bytes()));

    assert!(execute(&line, &chain, &identity, &queries()).starts_with("Error:"));
}

#[test]
fn reports_an_invalid_transaction_hash() {
    let identity = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&identity);

    assert!(execute("verify abcd", &chain, &identity, &queries()).starts_with("Error:"));
}
