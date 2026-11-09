use std::time::Duration;

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    consensus::consensus_algorithm::ConsensusAlgorithm,
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash,
    },
    mempool::{mempool_entry::MempoolEntry, Mempool},
    transaction::{
        transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
    },
};

use super::DummyConsensus;

fn create_entry(output_index: u32, fee: u64) -> MempoolEntry {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let tx = Transaction::new(
        vec![TransactionInput::new(
            Hash::zero(),
            output_index,
            &key_pair.public_key,
            &key_pair.private_key,
        )],
        vec![TransactionOutput {
            amount: 10,
            recipient: key_pair.public_key.clone(),
        }],
    );

    MempoolEntry::new(tx, fee)
}

fn create_funded_chain() -> (Blockchain, Transaction) {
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

    let chain = Blockchain::from_genesis(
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

    (chain, spend)
}

#[test]
fn selects_entries_by_descending_fee() {
    let mut mempool = Mempool::new();
    mempool.add_entry(create_entry(0, 1));
    mempool.add_entry(create_entry(1, 3));
    mempool.add_entry(create_entry(2, 2));

    let consensus = DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    let fees: Vec<u64> = consensus
        .select_mempool_entries_for_block(&mempool)
        .iter()
        .map(|entry| entry.fee)
        .collect();

    assert_eq!(fees, vec![3, 2, 1]);
}

#[test]
fn creates_a_block_with_the_selected_transactions() {
    let entry = create_entry(0, 1);
    let tx_hash = entry.tx.hash;

    let consensus = DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    let block = consensus
        .create_block(1, Hash::zero(), vec![entry])
        .ok()
        .unwrap();

    assert_eq!(block.index, 1);
    assert_eq!(block.previous_block_hash, Hash::zero());
    assert_eq!(block.transactions.len(), 1);
    assert_eq!(block.transactions[0].hash, tx_hash);
}

#[test]
fn verifies_a_block_it_created() {
    let consensus = DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    let block = consensus
        .create_block(1, Hash::zero(), vec![])
        .ok()
        .unwrap();

    assert!(consensus.verify_block(&block));
}

#[test]
fn produces_only_on_an_initialized_chain() {
    let consensus = DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    let (chain, _) = create_funded_chain();

    assert!(!consensus.should_produce_block(&Blockchain::new("test")));
    assert!(consensus.should_produce_block(&chain));
}

#[test]
fn step_adds_a_block_with_the_pending_transaction() {
    let (mut chain, spend) = create_funded_chain();
    let spend_hash = spend.hash;
    chain.add_transaction(spend);

    let mut consensus =
        DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    consensus.step(&mut chain);

    assert_eq!(chain.current_index(), 1);
    assert_eq!(chain.get_mempool_length(), 0);
    assert_eq!(chain.get_current_block().transactions[0].hash, spend_hash);
}

#[test]
fn step_adds_a_block_with_an_empty_mempool() {
    let (mut chain, _) = create_funded_chain();

    let mut consensus =
        DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    consensus.step(&mut chain);

    assert_eq!(chain.current_index(), 1);
}

#[test]
fn step_does_nothing_on_an_empty_chain() {
    let mut chain = Blockchain::new("test");

    let mut consensus =
        DummyConsensus::new(ActiveCryptoBackend::generate_keypair(), Duration::ZERO);
    consensus.step(&mut chain);

    assert!(!chain.is_initialized());
}
