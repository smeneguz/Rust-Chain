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
