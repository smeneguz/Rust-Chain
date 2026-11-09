use crate::{
    block::{block_metadata::BlockMetadata, Block},
    crypto::crypto_hasher::CryptoHash,
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash},
    init_test_logger,
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::Blockchain;

fn create_genesis_block() -> Block {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    Block::new(
        0,
        Hash::zero(),
        vec![Transaction::new(
            vec![],
            vec![TransactionOutput {
                amount: 100,
                recipient: key_pair.public_key.clone(),
            }],
        )],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    )
}

#[test]
fn adds_genesis_block() {
    let mut blockchain = Blockchain::new("test");

    assert_eq!(blockchain.is_initialized(), false);

    blockchain.add_block(create_genesis_block());

    assert!(blockchain.is_initialized());
    assert_eq!(blockchain.current_index(), 0);
}

#[test]
fn cannot_create_multiple_genesis_blocks() {
    let mut blockchain = Blockchain::new("test");

    assert_eq!(blockchain.is_initialized(), false);

    blockchain.add_block(create_genesis_block());

    assert_eq!(blockchain.is_initialized(), true);

    let second_insert_result = blockchain.add_block(create_genesis_block());

    assert_eq!(second_insert_result, false);
    assert!(blockchain.is_initialized());
    assert_eq!(blockchain.current_index(), 0);
}

#[test]
fn cannot_create_blocks_with_random_index() {
    let mut blockchain = Blockchain::new("test");
    let key_pair = ActiveCryptoBackend::generate_keypair();

    assert_eq!(blockchain.is_initialized(), false);

    let first_insert_result = blockchain.add_block(Block::new(
        10,
        Hash::zero(),
        vec![Transaction::new(
            vec![],
            vec![TransactionOutput {
                amount: 100,
                recipient: key_pair.public_key.clone(),
            }],
        )],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    ));

    assert_eq!(first_insert_result, true);
    assert_eq!(blockchain.pending_blocks_count(), 1);
    assert_eq!(blockchain.is_initialized(), false);

    // Add valid genesis block;
    blockchain.add_block(create_genesis_block());

    assert_eq!(blockchain.is_initialized(), true);
    assert_eq!(blockchain.current_index(), 0);

    let second_insert_result = blockchain.add_block(Block::new(
        10,
        Hash::zero(),
        vec![Transaction::new(
            vec![],
            vec![TransactionOutput {
                amount: 100,
                recipient: key_pair.public_key.clone(),
            }],
        )],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    ));

    assert_eq!(second_insert_result, true);
    assert_eq!(blockchain.current_index(), 0);
}

#[test]
fn adds_multiple_blocks() {
    let mut blockchain = Blockchain::new("test");
    let key_pair = ActiveCryptoBackend::generate_keypair();

    assert_eq!(blockchain.is_initialized(), false);

    blockchain.add_block(create_genesis_block());
    blockchain.add_block(Block::new(
        1,
        blockchain.get_block_with_index(0).unwrap().hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    ));

    assert_eq!(blockchain.current_index(), 1)
}

#[test]
fn adds_blocks_out_of_order_and_cleans_up() {
    init_test_logger();
    let mut blockchain = Blockchain::new("test");
    let key_pair = ActiveCryptoBackend::generate_keypair();

    assert_eq!(blockchain.is_initialized(), false);

    let block0 = create_genesis_block();
    let block1 = Block::new(
        1,
        block0.hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2 = Block::new(
        2,
        block1.hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2bis = Block::new(
        2,
        block1.hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2tris = Block::new(
        2,
        block1.hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block3wrong = Block::new(
        3,
        block0.hash,
        vec![Transaction::new(vec![], vec![])],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );

    let block2_clone = block2.clone();
    let another_block2_clone = block2.clone();

    blockchain.add_block(block1);
    blockchain.add_block(block2);
    blockchain.add_block(block2_clone);
    blockchain.add_block(another_block2_clone);
    blockchain.add_block(block2bis);
    blockchain.add_block(block2tris);
    blockchain.add_block(block3wrong);
    blockchain.add_block(block0);

    assert_eq!(blockchain.current_index(), 2);
    assert_eq!(blockchain.pending_blocks_count(), 0);
}
