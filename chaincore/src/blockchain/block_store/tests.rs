use std::{env::temp_dir, fs, path::PathBuf};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, KeyPair},
};

use super::BlockStore;

fn temporary_path() -> PathBuf {
    temp_dir().join(format!("rustchain-store-{}.jsonl", rand::random::<u64>()))
}

fn create_block(index: u32, previous: &Block, author: &KeyPair) -> Block {
    Block::new(
        index,
        previous.hash,
        vec![],
        BlockMetadata::None,
        &author.public_key,
        &author.private_key,
    )
}

fn create_genesis(author: &KeyPair) -> Block {
    Block::genesis(vec![], 0, &author.public_key, &author.private_key)
}

#[test]
fn reads_back_the_blocks_in_order() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let first = create_block(1, &genesis, &author);
    let second = create_block(2, &first, &author);
    let path = temporary_path();

    let mut store = BlockStore::open(&path).unwrap();
    store.append(&first).unwrap();
    store.append(&second).unwrap();
    drop(store);

    let blocks = BlockStore::open(&path).unwrap().read_blocks().unwrap();

    assert_eq!(blocks, vec![first, second]);

    fs::remove_file(path).unwrap();
}

#[test]
fn an_empty_store_has_no_blocks() {
    let path = temporary_path();

    assert!(BlockStore::open(&path)
        .unwrap()
        .read_blocks()
        .unwrap()
        .is_empty());

    fs::remove_file(path).unwrap();
}
