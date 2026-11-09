use std::time::Duration;

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    consensus::consensus_algorithm::ConsensusAlgorithm,
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash, KeyPair,
    },
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::{adjust_difficulty, leading_zero_bits, ProofOfWork, ProofOfWorkSettings};

fn settings(difficulty: u32) -> ProofOfWorkSettings {
    ProofOfWorkSettings {
        initial_difficulty: difficulty,
        block_reward: 50,
        target_block_time: Duration::from_millis(1000),
        adjustment_interval: 4,
    }
}

fn create_funded_chain(owner: &KeyPair) -> Blockchain {
    let mut chain = Blockchain::from_genesis(
        "test",
        Block::genesis(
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
        ),
    );

    chain.set_block_reward(50);

    chain
}

#[test]
fn counts_the_leading_zero_bits() {
    assert_eq!(leading_zero_bits(&[0xff]), 0);
    assert_eq!(leading_zero_bits(&[0x0f]), 4);
    assert_eq!(leading_zero_bits(&[0x00, 0x80]), 8);
    assert_eq!(leading_zero_bits(&[0x00, 0x01]), 15);
}

#[test]
fn mines_a_block_that_meets_the_difficulty() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let pow = ProofOfWork::new(miner, settings(8));

    let block = pow.create_block(1, Hash::zero(), vec![]).unwrap();

    assert!(leading_zero_bits(block.hash.as_bytes()) >= 8);
    assert!(pow.verify_block(&block));
}

#[test]
fn rejects_a_block_without_enough_work() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let pow = ProofOfWork::new(miner.clone(), settings(8));

    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::PoW {
            difficulty: 200,
            nonce: 0,
        },
        &miner.public_key,
        &miner.private_key,
    );

    assert!(!pow.verify_block(&block));
}

#[test]
fn rejects_a_block_with_other_metadata() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let pow = ProofOfWork::new(miner.clone(), settings(8));

    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::PoA,
        &miner.public_key,
        &miner.private_key,
    );

    assert!(!pow.verify_block(&block));
}

#[test]
fn adds_a_mined_block_to_the_chain() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&miner);
    let pow = ProofOfWork::new(miner, settings(8));

    pow.produce_block(&mut chain);

    assert_eq!(chain.current_index(), 1);
}

#[test]
fn a_step_stops_after_a_limited_number_of_attempts() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&miner);
    let mut pow = ProofOfWork::new(miner, settings(200));

    pow.step(&mut chain);

    assert_eq!(chain.current_index(), 0);
    assert!(pow.candidate.is_some());
}

#[test]
fn repeated_steps_produce_a_block() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&miner);
    let mut pow = ProofOfWork::new(miner, settings(8));

    for _ in 0..1000 {
        pow.step(&mut chain);

        if chain.current_index() == 1 {
            break;
        }
    }

    assert_eq!(chain.current_index(), 1);
}

#[test]
fn abandons_the_candidate_when_the_chain_advances() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&miner);
    let mut pow = ProofOfWork::new(miner.clone(), settings(200));

    pow.step(&mut chain);

    let block = Block::new(
        1,
        chain.get_current_block().hash,
        vec![],
        BlockMetadata::None,
        &miner.public_key,
        &miner.private_key,
    );
    assert!(chain.add_block(block));

    pow.step(&mut chain);

    assert_eq!(
        pow.candidate.as_ref().unwrap().previous_block_hash,
        chain.get_current_block().hash
    );
}

#[test]
fn pays_the_reward_and_the_fees_to_the_miner() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&sender);

    let transfer = chain
        .create_transfer(&sender, &recipient.public_key, 30, 5)
        .unwrap();
    assert!(chain.add_transaction(transfer));

    let pow = ProofOfWork::new(miner.clone(), settings(8));
    pow.produce_block(&mut chain);

    assert_eq!(chain.get_balance(&miner.public_key), 55);
    assert_eq!(chain.get_balance(&recipient.public_key), 30);
}

#[test]
fn raises_or_lowers_the_difficulty_from_the_elapsed_time() {
    assert_eq!(adjust_difficulty(10, 400, 1000), 11);
    assert_eq!(adjust_difficulty(10, 1000, 1000), 10);
    assert_eq!(adjust_difficulty(10, 2500, 1000), 9);
    assert_eq!(adjust_difficulty(1, 2500, 1000), 1);
}

fn add_block_at(chain: &mut Blockchain, miner: &KeyPair, timestamp: u128, difficulty: u32) {
    let block = Block::with_timestamp(
        chain.current_index() + 1,
        chain.get_current_block().hash,
        vec![],
        timestamp,
        BlockMetadata::PoW {
            difficulty,
            nonce: 0,
        },
        &miner.public_key,
        &miner.private_key,
    );

    assert!(chain.add_block(block));
}

#[test]
fn expects_a_higher_difficulty_after_a_fast_window() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&miner);
    let pow = ProofOfWork::new(miner.clone(), settings(8));

    for offset in 0..7 {
        add_block_at(&mut chain, &miner, 1_000 + offset, 8);
    }

    assert_eq!(pow.expected_difficulty(&chain, 7), 8);
    assert_eq!(pow.expected_difficulty(&chain, 8), 9);
}

#[test]
fn rejects_a_block_declaring_the_wrong_difficulty() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&miner);
    let pow = ProofOfWork::new(miner, settings(8));
    let easier = ProofOfWork::new(ActiveCryptoBackend::generate_keypair(), settings(1));

    let block = easier
        .create_block(1, chain.get_current_block().hash, vec![])
        .unwrap();

    assert!(!pow.verify_block_in_chain(&chain, &block));
}

#[test]
fn rejects_a_block_from_the_far_future() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&miner);
    let pow = ProofOfWork::new(miner.clone(), settings(1));

    let mut nonce = 0;
    let block = loop {
        let block = Block::with_timestamp(
            1,
            chain.get_current_block().hash,
            vec![],
            u128::from(u64::MAX),
            BlockMetadata::PoW {
                difficulty: 1,
                nonce,
            },
            &miner.public_key,
            &miner.private_key,
        );

        if pow.verify_block(&block) {
            break block;
        }

        nonce += 1;
    };

    assert!(!pow.verify_block_in_chain(&chain, &block));
}

#[test]
fn accepts_a_mined_block_on_the_chain() {
    let miner = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&miner);
    let pow = ProofOfWork::new(miner, settings(8));

    let block = pow
        .create_block(1, chain.get_current_block().hash, vec![])
        .unwrap();

    assert!(pow.verify_block_in_chain(&chain, &block));
}
