use crate::{
    block::block_metadata::BlockMetadata,
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash,
    },
    transaction::{
        transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
    },
};

use super::Block;

#[test]
fn create_block() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let author = ActiveCryptoBackend::generate_keypair();

    let output = TransactionOutput {
        recipient: key_pair.public_key.clone(),
        amount: 200,
    };

    let tx0 = Transaction::new(vec![], vec![output]);

    let block1 = Block::new(
        0,
        Hash::zero(),
        vec![tx0],
        BlockMetadata::None,
        &author.public_key,
        &author.private_key,
    );

    assert_ne!(block1.hash, Hash::zero());
    assert_eq!(block1.transactions.len(), 1);
    assert!(block1.is_valid());

    let output1 = TransactionOutput {
        recipient: author.public_key.clone(),
        amount: 5,
    };
    let output2 = TransactionOutput {
        recipient: key_pair.public_key.clone(),
        amount: 195,
    };

    let outputs = vec![output1, output2];
    let input = TransactionInput::new(
        block1.transactions[0].hash,
        0,
        &key_pair.public_key,
        &key_pair.private_key,
        &outputs,
    );

    let tx1 = Transaction::new(vec![input], outputs);
    let block2 = Block::new(
        1,
        block1.hash,
        vec![tx1],
        BlockMetadata::None,
        &author.public_key,
        &author.private_key,
    );

    assert_ne!(block2.hash, block1.hash);
    assert_eq!(block2.previous_block_hash, block1.hash);
    assert_eq!(block2.transactions.len(), 1);
    assert!(block2.is_valid());
}

#[test]
fn genesis_block_does_not_depend_on_the_clock() {
    let author = ActiveCryptoBackend::generate_keypair();

    let first = Block::genesis(vec![], 1000, &author.public_key, &author.private_key);
    std::thread::sleep(std::time::Duration::from_millis(5));
    let second = Block::genesis(vec![], 1000, &author.public_key, &author.private_key);

    assert_eq!(first.hash, second.hash);
    assert!(first.is_genesis_block());
}

#[test]
fn block_survives_the_json_round_trip() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::PoA,
        &key_pair.public_key,
        &key_pair.private_key,
    );

    let json = serde_json::to_string(&block).unwrap();
    let decoded: Block = serde_json::from_str(&json).unwrap();

    assert_eq!(decoded, block);
    assert!(decoded.is_valid());
}

#[test]
fn rejects_a_block_signed_by_another_key() {
    let victim = ActiveCryptoBackend::generate_keypair();
    let attacker = ActiveCryptoBackend::generate_keypair();

    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::None,
        &victim.public_key,
        &attacker.private_key,
    );

    assert!(!block.is_valid());
}

#[test]
fn proof_of_work_metadata_changes_with_the_nonce() {
    let first = BlockMetadata::PoW {
        difficulty: 8,
        nonce: 1,
    };
    let second = BlockMetadata::PoW {
        difficulty: 8,
        nonce: 2,
    };

    assert_ne!(first.hash(), second.hash());
}

#[test]
fn each_difficulty_bit_doubles_the_work() {
    let work = |difficulty| {
        BlockMetadata::PoW {
            difficulty,
            nonce: 0,
        }
        .work()
    };

    assert_eq!(work(8), 256);
    assert_eq!(work(9), 512);
    assert_eq!(work(200), u128::MAX);
    assert_eq!(BlockMetadata::PoA.work(), 0);
}

#[test]
fn the_block_hash_changes_with_the_transactions() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let output = TransactionOutput {
        recipient: key_pair.public_key.clone(),
        amount: 5,
    };

    let first = Transaction::coinbase(1, vec![output.clone()]);
    let second = Transaction::coinbase(2, vec![output]);

    assert_ne!(
        Block::compute_transactions_root(&[first.clone()]),
        Block::compute_transactions_root(&[second.clone()])
    );

    let mut block = Block::with_timestamp(
        1,
        Hash::zero(),
        vec![first],
        0,
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );

    assert!(block.is_valid());

    block.transactions = vec![second];

    assert!(!block.is_valid());
}

fn signed_block(key_pair: &crate::crypto::KeyPair) -> Block {
    Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    )
}

#[test]
fn the_header_of_a_block_is_valid() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    assert!(signed_block(&key_pair).header().is_valid());
}

#[test]
fn a_header_with_an_altered_root_is_not_valid() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let mut header = signed_block(&key_pair).header();

    header.transactions_root = header.hash;

    assert!(!header.is_valid());
}

#[test]
fn a_header_signed_by_another_key_is_not_valid() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let mut header = signed_block(&key_pair).header();

    header.author = other.public_key;

    assert!(!header.is_valid());
}
