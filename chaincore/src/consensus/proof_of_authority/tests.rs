use std::{
    sync::{Arc, Mutex},
    thread::sleep,
    time::Duration,
};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    consensus::{consensus_algorithm::ConsensusAlgorithm, Consensus},
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash, KeyPair,
    },
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::ProofOfAuthority;

const BLOCK_TIME: Duration = Duration::from_millis(20);

fn create_chain() -> Blockchain {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    Blockchain::from_genesis(
        "test",
        Block::new(
            0,
            Hash::zero(),
            vec![],
            BlockMetadata::PoA,
            &key_pair.public_key,
            &key_pair.private_key,
        ),
    )
}

fn create_validator(
    validators: &[&KeyPair],
    local: &KeyPair,
    block_time: Duration,
) -> ProofOfAuthority {
    let mut poa = ProofOfAuthority::new(block_time);

    for validator in validators {
        poa.add_signer(&validator.public_key);
    }

    poa.set_signer(local);

    poa
}

#[test]
fn signer_order_does_not_depend_on_insertion_order() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let c = ActiveCryptoBackend::generate_keypair();

    let mut first = ProofOfAuthority::new(BLOCK_TIME);
    first.add_signer(&a.public_key);
    first.add_signer(&b.public_key);
    first.add_signer(&c.public_key);

    let mut second = ProofOfAuthority::new(BLOCK_TIME);
    second.add_signer(&c.public_key);
    second.add_signer(&a.public_key);
    second.add_signer(&b.public_key);

    assert_eq!(first.signers(), second.signers());
}

#[test]
fn does_not_add_the_same_signer_twice() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new(BLOCK_TIME);

    assert!(poa.add_signer(&key_pair.public_key));
    assert!(!poa.add_signer(&key_pair.public_key));
    assert_eq!(poa.signers().len(), 1);
}

#[test]
fn removes_a_signer() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new(BLOCK_TIME);
    poa.add_signer(&key_pair.public_key);

    assert!(poa.remove_signer(key_pair.public_key.clone()));
    assert!(!poa.is_signer_valid(&key_pair.public_key));
    assert!(!poa.remove_signer(key_pair.public_key.clone()));
}

#[test]
fn has_no_expected_signer_without_validators() {
    let poa = ProofOfAuthority::new(BLOCK_TIME);

    assert_eq!(poa.expected_signer(1), None);
}

#[test]
fn rotates_expected_signer_with_block_index() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let c = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new(BLOCK_TIME);
    poa.add_signer(&a.public_key);
    poa.add_signer(&b.public_key);
    poa.add_signer(&c.public_key);

    let signers = poa.signers().to_vec();

    for index in 0..9u32 {
        assert_eq!(
            poa.expected_signer(index),
            Some(&signers[index as usize % 3])
        );
    }
}

#[test]
fn accepts_only_an_authorized_local_signer() {
    let authorized = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new(BLOCK_TIME);
    poa.add_signer(&authorized.public_key);

    assert!(poa.set_signer(&authorized));
    assert!(!poa.set_signer(&other));
}

#[test]
fn fails_to_create_a_block_without_a_local_signer() {
    let poa = ProofOfAuthority::new(BLOCK_TIME);

    assert!(poa.create_block(1, Hash::zero(), vec![]).is_err());
}

#[test]
fn verifies_a_block_from_an_authorized_validator() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&key_pair], &key_pair, BLOCK_TIME);

    let block = poa.create_block(1, Hash::zero(), vec![]).unwrap();

    assert!(poa.verify_block(&block));
}

#[test]
fn rejects_a_block_from_an_unknown_author() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let validator = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&validator], &validator, BLOCK_TIME);

    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::PoA,
        &key_pair.public_key,
        &key_pair.private_key,
    );

    assert!(!poa.verify_block(&block));
}

#[test]
fn does_not_produce_without_a_local_signer() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new(Duration::ZERO);
    poa.add_signer(&key_pair.public_key);

    assert!(!poa.should_produce_block(&create_chain()));
}

#[test]
fn does_not_produce_on_an_empty_chain() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&key_pair], &key_pair, Duration::ZERO);

    assert!(!poa.should_produce_block(&Blockchain::new("test")));
}

#[test]
fn produces_only_on_its_own_turn() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let chain = create_chain();

    let poa_a = create_validator(&[&a, &b], &a, Duration::ZERO);
    let poa_b = create_validator(&[&a, &b], &b, Duration::ZERO);

    assert_ne!(
        poa_a.should_produce_block(&chain),
        poa_b.should_produce_block(&chain)
    );
    assert_eq!(
        poa_a.should_produce_block(&chain),
        poa_a.expected_signer(1) == Some(&a.public_key)
    );
}

#[test]
fn waits_for_the_block_time() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&key_pair], &key_pair, Duration::from_secs(3600));

    assert!(!poa.should_produce_block(&create_chain()));
}

#[test]
fn validators_take_turns_on_the_same_chain() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();

    let blockchain = Arc::new(Mutex::new(create_chain()));

    let mut consensus_a = Consensus::new();
    let mut consensus_b = Consensus::new();

    consensus_a.start_consensus(
        create_validator(&[&a, &b], &a, BLOCK_TIME),
        Arc::clone(&blockchain),
    );
    consensus_b.start_consensus(
        create_validator(&[&a, &b], &b, BLOCK_TIME),
        Arc::clone(&blockchain),
    );

    sleep(Duration::from_millis(500));

    consensus_a.stop_consensus();
    consensus_b.stop_consensus();

    let rules = create_validator(&[&a, &b], &a, BLOCK_TIME);
    let blockchain = blockchain.lock().unwrap();

    assert!(blockchain.current_index() >= 2);

    for index in 1..=blockchain.current_index() {
        let block = blockchain.get_block_with_index(index).unwrap();

        assert_eq!(Some(&block.author), rules.expected_signer(index));
    }
}

fn create_funded_chain(owner: &KeyPair) -> Blockchain {
    Blockchain::from_genesis(
        "test",
        Block::new(
            0,
            Hash::zero(),
            vec![Transaction::new(
                vec![],
                vec![TransactionOutput {
                    amount: 100,
                    recipient: owner.public_key.clone(),
                }],
            )],
            BlockMetadata::PoA,
            &owner.public_key,
            &owner.private_key,
        ),
    )
}

#[test]
fn pays_the_fees_of_the_block_to_the_validator() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let validator = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&validator], &validator, Duration::ZERO);
    let mut chain = create_funded_chain(&sender);

    let transfer = chain
        .create_transfer(&sender, &recipient.public_key, 30, 5)
        .unwrap();
    assert!(chain.add_transaction(transfer));

    poa.produce_block(&mut chain);

    assert!(chain
        .get_current_block()
        .get_coinbase_transaction()
        .is_some());
    assert_eq!(chain.get_balance(&validator.public_key), 5);
    assert_eq!(chain.get_balance(&recipient.public_key), 30);
    assert_eq!(chain.get_balance(&sender.public_key), 65);
    assert_eq!(chain.get_mempool_length(), 0);
}

#[test]
fn creates_no_coinbase_for_a_block_without_fees() {
    let validator = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&validator], &validator, Duration::ZERO);

    let block = poa.create_block(1, Hash::zero(), vec![]).unwrap();

    assert!(block.transactions.is_empty());
}

#[test]
fn pays_every_block_when_the_fees_are_the_same() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let validator = ActiveCryptoBackend::generate_keypair();
    let poa = create_validator(&[&validator], &validator, Duration::ZERO);
    let mut chain = create_funded_chain(&sender);

    for _ in 0..2 {
        let transfer = chain
            .create_transfer(&sender, &recipient.public_key, 10, 5)
            .unwrap();
        assert!(chain.add_transaction(transfer));

        poa.produce_block(&mut chain);
    }

    assert_eq!(chain.get_balance(&validator.public_key), 10);
}

#[test]
fn rejects_a_block_out_of_turn() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let rules = create_validator(&[&a, &b], &a, BLOCK_TIME);

    let out_of_turn = if rules.expected_signer(1) == Some(&a.public_key) {
        &b
    } else {
        &a
    };

    let block = Block::new(
        1,
        Hash::zero(),
        vec![],
        BlockMetadata::PoA,
        &out_of_turn.public_key,
        &out_of_turn.private_key,
    );

    assert!(!rules.verify_block(&block));
}
