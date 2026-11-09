use crate::{
    block::Block,
    blockchain::{utxo_set::UtxoSet, Blockchain},
    consensus::{
        consensus_algorithm::ConsensusAlgorithm,
        proof_of_work::{ProofOfWork, ProofOfWorkSettings},
    },
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash, KeyPair,
    },
    mempool::mempool_entry::MempoolEntry,
    transaction::{transaction_output::TransactionOutput, Transaction},
};
use std::time::Duration;

const REWARD: u64 = 50;

fn create_chain(owner: &KeyPair) -> (Blockchain, Block) {
    let genesis = Block::genesis(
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
    );

    let mut chain = Blockchain::from_genesis("test", genesis.clone());
    chain.set_block_reward(REWARD);

    (chain, genesis)
}

fn mine(
    miner: &KeyPair,
    difficulty: u32,
    index: u32,
    previous: Hash,
    entries: Vec<MempoolEntry>,
) -> Block {
    let settings = ProofOfWorkSettings {
        initial_difficulty: difficulty,
        block_reward: REWARD,
        target_block_time: Duration::from_millis(1000),
        adjustment_interval: 1000,
    };

    ProofOfWork::new(miner.clone(), settings)
        .create_block(index, previous, entries)
        .unwrap()
}

#[test]
fn reverting_a_block_restores_the_unspent_outputs() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let (chain, genesis) = create_chain(&owner);

    let transfer = chain
        .create_transfer(&owner, &recipient.public_key, 30, 5)
        .unwrap();
    let block = mine(
        &owner,
        4,
        1,
        genesis.hash,
        vec![MempoolEntry::new(transfer, 5)],
    );

    let mut set = UtxoSet::new();
    set.update_utxos_for_block(&genesis);
    set.update_utxos_for_block(&block);

    assert_eq!(set.unspent_for(&recipient.public_key).len(), 1);

    set.revert_block(&block);

    assert!(set.unspent_for(&recipient.public_key).is_empty());
    assert_eq!(set.unspent_for(&owner.public_key).len(), 1);
}

#[test]
fn keeps_a_competing_block_without_changing_the_chain() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let a1 = mine(&first, 4, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);

    assert!(chain.add_block(a1.clone()));
    assert!(chain.add_block(b1.clone()));

    assert_eq!(chain.get_current_block().hash, a1.hash);
    assert_eq!(chain.side_blocks_count(), 1);
    assert!(chain.has_block(&b1.hash));
    assert_eq!(chain.get_balance(&second.public_key), 0);
}

#[test]
fn does_not_keep_a_competing_block_without_its_work() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    assert!(chain.add_block(mine(&first, 4, 1, genesis.hash, vec![])));

    let forged = Block::new(
        1,
        genesis.hash,
        vec![],
        crate::block::block_metadata::BlockMetadata::PoW {
            difficulty: 200,
            nonce: 0,
        },
        &second.public_key,
        &second.private_key,
    );

    assert!(!chain.add_block(forged));
    assert_eq!(chain.side_blocks_count(), 0);
}

#[test]
fn switches_to_the_branch_with_more_work() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let a1 = mine(&first, 4, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);
    let b2 = mine(&second, 4, 2, b1.hash, vec![]);

    assert!(chain.add_block(a1.clone()));
    assert!(chain.add_block(b1));
    assert_eq!(chain.get_current_block().hash, a1.hash);

    assert!(chain.add_block(b2.clone()));

    assert_eq!(chain.current_index(), 2);
    assert_eq!(chain.get_current_block().hash, b2.hash);
    assert_eq!(chain.get_balance(&first.public_key), 0);
    assert_eq!(chain.get_balance(&second.public_key), 2 * REWARD);
    assert!(chain.has_block(&a1.hash));
}

#[test]
fn stays_on_a_shorter_chain_with_more_work() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let a1 = mine(&first, 8, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 1, 1, genesis.hash, vec![]);
    let b2 = mine(&second, 1, 2, b1.hash, vec![]);

    assert!(chain.add_block(a1.clone()));
    assert!(chain.add_block(b1));
    assert!(chain.add_block(b2));

    assert_eq!(chain.get_current_block().hash, a1.hash);
}

#[test]
fn returns_the_transactions_of_the_abandoned_blocks_to_the_mempool() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let transfer = chain
        .create_transfer(&owner, &recipient.public_key, 30, 5)
        .unwrap();
    let a1 = mine(
        &first,
        4,
        1,
        genesis.hash,
        vec![MempoolEntry::new(transfer, 5)],
    );
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);
    let b2 = mine(&second, 4, 2, b1.hash, vec![]);

    assert!(chain.add_block(a1));
    assert_eq!(chain.get_balance(&recipient.public_key), 30);

    assert!(chain.add_block(b1));
    assert!(chain.add_block(b2));

    assert_eq!(chain.get_balance(&recipient.public_key), 0);
    assert_eq!(chain.get_balance(&owner.public_key), 100);
    assert_eq!(chain.get_mempool_length(), 1);
}

#[test]
fn keeps_the_chain_when_the_heavier_branch_is_invalid() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let a1 = mine(&first, 4, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);

    let invalid = Transaction::transfer(
        &[(Hash::zero(), 0)],
        &second,
        vec![TransactionOutput {
            amount: 10,
            recipient: second.public_key.clone(),
        }],
    );
    let b2 = mine(&second, 4, 2, b1.hash, vec![MempoolEntry::new(invalid, 0)]);

    assert!(chain.add_block(a1.clone()));
    assert!(chain.add_block(b1));
    assert!(chain.add_block(b2));

    assert_eq!(chain.current_index(), 1);
    assert_eq!(chain.get_current_block().hash, a1.hash);
    assert_eq!(chain.get_balance(&first.public_key), REWARD);
    assert_eq!(chain.get_balance(&second.public_key), 0);
}

#[test]
fn can_return_to_a_branch_that_was_abandoned() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let a1 = mine(&first, 4, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);
    let b2 = mine(&second, 4, 2, b1.hash, vec![]);
    let a2 = mine(&first, 4, 2, a1.hash, vec![]);
    let a3 = mine(&first, 4, 3, a2.hash, vec![]);

    assert!(chain.add_block(a1));
    assert!(chain.add_block(b1));
    assert!(chain.add_block(b2));
    assert!(chain.add_block(a2));
    assert!(chain.add_block(a3.clone()));

    assert_eq!(chain.get_current_block().hash, a3.hash);
    assert_eq!(chain.get_balance(&first.public_key), 3 * REWARD);
    assert_eq!(chain.get_balance(&second.public_key), 0);
}

#[test]
fn proof_of_authority_blocks_do_not_compete() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);

    let first = Block::new(
        1,
        genesis.hash,
        vec![],
        crate::block::block_metadata::BlockMetadata::PoA,
        &owner.public_key,
        &owner.private_key,
    );
    let second = Block::new(
        1,
        genesis.hash,
        vec![],
        crate::block::block_metadata::BlockMetadata::PoA,
        &other.public_key,
        &other.private_key,
    );

    assert!(chain.add_block(first.clone()));
    assert!(!chain.add_block(second));

    assert_eq!(chain.get_current_block().hash, first.hash);
    assert_eq!(chain.side_blocks_count(), 0);
}

#[test]
fn stores_the_new_chain_after_a_reorganization() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first = ActiveCryptoBackend::generate_keypair();
    let second = ActiveCryptoBackend::generate_keypair();
    let (mut chain, genesis) = create_chain(&owner);
    let path = std::env::temp_dir().join(format!("rustchain-fork-{}.jsonl", rand::random::<u64>()));

    chain.restore_from(&path).unwrap();

    let a1 = mine(&first, 4, 1, genesis.hash, vec![]);
    let b1 = mine(&second, 4, 1, genesis.hash, vec![]);
    let b2 = mine(&second, 4, 2, b1.hash, vec![]);
    let b3 = mine(&second, 4, 3, b2.hash, vec![]);

    assert!(chain.add_block(a1));
    assert!(chain.add_block(b1));
    assert!(chain.add_block(b2));
    assert!(chain.add_block(b3.clone()));
    drop(chain);

    let mut restored = Blockchain::from_genesis("test", genesis);
    restored.set_block_reward(REWARD);
    restored.restore_from(&path).unwrap();

    assert_eq!(restored.current_index(), 3);
    assert_eq!(restored.get_current_block().hash, b3.hash);

    std::fs::remove_file(path).unwrap();
}
