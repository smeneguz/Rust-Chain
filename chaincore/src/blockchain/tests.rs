use crate::{
    block::{block_metadata::BlockMetadata, Block},
    crypto::crypto_hasher::CryptoHash,
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash},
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
