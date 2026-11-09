use crate::{
    block::Block,
    blockchain::{utxo_set::UtxoSet, Blockchain},
    consensus::{
        consensus_algorithm::ConsensusAlgorithm,
        proof_of_work::{ProofOfWork, ProofOfWorkSettings},
    },
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash, KeyPair},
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
