use std::{
    sync::{Arc, Mutex},
    thread::sleep,
    time::Duration,
};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    consensus::{dummy_consensus::DummyConsensus, Consensus},
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash,
    },
    transaction::{
        transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
    },
};

#[test]
fn starts_and_stops_consensus() {
    let mut consensus = Consensus::new();
    let blockchain = Arc::new(Mutex::new(Blockchain::new("test")));

    assert!(!consensus.is_running());

    consensus.start_consensus(
        DummyConsensus::new(
            ActiveCryptoBackend::generate_keypair(),
            Duration::from_millis(10),
        ),
        blockchain,
    );
    assert!(consensus.is_running());

    consensus.stop_consensus();
    assert!(!consensus.is_running());
}

#[test]
fn produces_a_block_from_its_own_thread() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let funding = Transaction::new(
        vec![],
        vec![TransactionOutput {
            amount: 100,
            recipient: key_pair.public_key.clone(),
        }],
    );
    let spend = Transaction::new(
        vec![TransactionInput::new(
            funding.hash,
            0,
            &key_pair.public_key,
            &key_pair.private_key,
        )],
        vec![TransactionOutput {
            amount: 90,
            recipient: key_pair.public_key.clone(),
        }],
    );

    let mut blockchain = Blockchain::from_genesis(
        "test",
        Block::new(
            0,
            Hash::zero(),
            vec![funding],
            BlockMetadata::None,
            &key_pair.public_key,
            &key_pair.private_key,
        ),
    );
    blockchain.add_transaction(spend);

    let blockchain = Arc::new(Mutex::new(blockchain));
    let mut consensus = Consensus::new();

    consensus.start_consensus(
        DummyConsensus::new(
            ActiveCryptoBackend::generate_keypair(),
            Duration::from_millis(10),
        ),
        Arc::clone(&blockchain),
    );
    sleep(Duration::from_millis(200));
    consensus.stop_consensus();

    let blockchain = blockchain.lock().unwrap();

    assert!(blockchain.current_index() >= 1);
    assert_eq!(blockchain.get_mempool_length(), 0);
}
