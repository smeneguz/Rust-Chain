use std::{env::temp_dir, fs, path::PathBuf};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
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

fn create_chain(genesis: &Block, path: &PathBuf) -> Blockchain {
    let mut chain = Blockchain::from_genesis("test", genesis.clone());

    chain.restore_from(path).unwrap();

    chain
}

#[test]
fn restores_the_chain_after_a_restart() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let path = temporary_path();

    let mut chain = create_chain(&genesis, &path);
    let first = create_block(1, &genesis, &author);
    let second = create_block(2, &first, &author);
    assert!(chain.add_block(first));
    assert!(chain.add_block(second.clone()));
    drop(chain);

    let restored = create_chain(&genesis, &path);

    assert_eq!(restored.current_index(), 2);
    assert_eq!(restored.get_current_block().hash, second.hash);

    fs::remove_file(path).unwrap();
}

#[test]
fn does_not_store_the_restored_blocks_twice() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let path = temporary_path();

    let mut chain = create_chain(&genesis, &path);
    assert!(chain.add_block(create_block(1, &genesis, &author)));
    drop(chain);

    drop(create_chain(&genesis, &path));

    assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 1);

    fs::remove_file(path).unwrap();
}

#[test]
fn refuses_a_file_with_an_altered_block() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let path = temporary_path();

    let mut chain = create_chain(&genesis, &path);
    assert!(chain.add_block(create_block(1, &genesis, &author)));
    drop(chain);

    let altered = fs::read_to_string(&path)
        .unwrap()
        .replace("\"index\":1", "\"index\":2");
    fs::write(&path, altered).unwrap();

    let mut chain = Blockchain::from_genesis("test", genesis);

    assert!(chain.restore_from(&path).is_err());

    fs::remove_file(path).unwrap();
}

#[test]
fn discards_a_block_written_only_in_part() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let path = temporary_path();

    let mut chain = create_chain(&genesis, &path);
    let first = create_block(1, &genesis, &author);
    assert!(chain.add_block(first.clone()));
    drop(chain);

    let mut content = fs::read_to_string(&path).unwrap();
    content.push_str("{\"index\":2,\"hash\":\"ab");
    fs::write(&path, content).unwrap();

    let mut chain = create_chain(&genesis, &path);
    assert_eq!(chain.current_index(), 1);

    assert!(chain.add_block(create_block(2, &first, &author)));
    drop(chain);

    assert_eq!(create_chain(&genesis, &path).current_index(), 2);

    fs::remove_file(path).unwrap();
}

#[test]
fn refuses_a_file_with_a_missing_block() {
    let author = ActiveCryptoBackend::generate_keypair();
    let genesis = create_genesis(&author);
    let path = temporary_path();

    let mut chain = create_chain(&genesis, &path);
    let first = create_block(1, &genesis, &author);
    let second = create_block(2, &first, &author);
    let third = create_block(3, &second, &author);
    assert!(chain.add_block(first));
    assert!(chain.add_block(second));
    assert!(chain.add_block(third));
    drop(chain);

    let lines: Vec<String> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    fs::write(&path, format!("{}\n{}\n", lines[0], lines[2])).unwrap();

    let mut chain = Blockchain::from_genesis("test", genesis);

    assert!(chain.restore_from(&path).is_err());

    fs::remove_file(path).unwrap();
}
