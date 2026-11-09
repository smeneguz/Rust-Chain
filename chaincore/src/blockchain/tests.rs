use crate::{
    block::{block_metadata::BlockMetadata, Block},
    crypto::crypto_hasher::CryptoHash,
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash, KeyPair},
    init_test_logger,
    transaction::{
        transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
    },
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
        vec![],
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
        vec![],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2 = Block::new(
        2,
        block1.hash,
        vec![],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2bis = Block::new(
        2,
        block1.hash,
        vec![],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block2tris = Block::new(
        2,
        block1.hash,
        vec![],
        BlockMetadata::None,
        &key_pair.public_key,
        &key_pair.private_key,
    );
    let block3wrong = Block::new(
        3,
        block0.hash,
        vec![],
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
            BlockMetadata::None,
            &owner.public_key,
            &owner.private_key,
        ),
    )
}

#[test]
fn balance_counts_only_the_unspent_outputs_of_the_owner() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    assert_eq!(chain.get_balance(&owner.public_key), 100);
    assert_eq!(chain.get_balance(&other.public_key), 0);

    let spend = Transaction::transfer(
        &[(chain.get_current_block().transactions[0].hash, 0)],
        &owner,
        vec![
            TransactionOutput {
                amount: 30,
                recipient: other.public_key.clone(),
            },
            TransactionOutput {
                amount: 70,
                recipient: owner.public_key.clone(),
            },
        ],
    );

    let block = Block::new(
        1,
        chain.get_current_block().hash,
        vec![spend],
        BlockMetadata::None,
        &owner.public_key,
        &owner.private_key,
    );

    assert!(chain.add_block(block));
    assert_eq!(chain.get_balance(&owner.public_key), 70);
    assert_eq!(chain.get_balance(&other.public_key), 30);
}

#[test]
fn transfer_returns_the_change_to_the_sender() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&sender);

    let tx = chain
        .create_transfer(&sender, &recipient.public_key, 30, 5)
        .unwrap();

    assert_eq!(tx.outputs.len(), 2);
    assert_eq!(tx.outputs[0].recipient, recipient.public_key);
    assert_eq!(tx.outputs[0].amount, 30);
    assert_eq!(tx.outputs[1].recipient, sender.public_key);
    assert_eq!(tx.outputs[1].amount, 65);
    assert_eq!(chain.calculate_transaction_fees(&tx).unwrap(), 5);
}

#[test]
fn transfer_has_no_change_when_the_outputs_are_spent_exactly() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&sender);

    let tx = chain
        .create_transfer(&sender, &recipient.public_key, 95, 5)
        .unwrap();

    assert_eq!(tx.outputs.len(), 1);
}

#[test]
fn transfer_is_not_created_without_enough_funds() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let chain = create_funded_chain(&sender);

    assert!(chain
        .create_transfer(&sender, &recipient.public_key, 100, 1)
        .is_none());
}

#[test]
fn rejects_a_transaction_spending_an_output_reserved_in_the_mempool() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&sender);

    let first = chain
        .create_transfer(&sender, &recipient.public_key, 30, 5)
        .unwrap();
    let second = chain
        .create_transfer(&sender, &recipient.public_key, 10, 5)
        .unwrap();

    assert!(chain.add_transaction(first));
    assert!(!chain.add_transaction(second));
    assert_eq!(chain.get_mempool_length(), 1);
}

#[test]
fn rejects_a_transaction_received_twice() {
    let sender = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&sender);

    let transfer = chain
        .create_transfer(&sender, &recipient.public_key, 30, 5)
        .unwrap();

    assert!(chain.add_transaction(transfer.clone()));
    assert!(!chain.add_transaction(transfer));
    assert_eq!(chain.get_mempool_length(), 1);
}

#[test]
fn returns_the_blocks_from_a_height_up_to_a_limit() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    for index in 1..=3 {
        let block = Block::new(
            index,
            chain.get_current_block().hash,
            vec![],
            BlockMetadata::None,
            &owner.public_key,
            &owner.private_key,
        );

        assert!(chain.add_block(block));
    }

    let blocks = chain.get_blocks_from(2, 1);

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].index, 2);
    assert_eq!(chain.get_blocks_from(2, 10).len(), 2);
}

fn pay(recipient: &KeyPair, amount: u64) -> TransactionOutput {
    TransactionOutput {
        amount,
        recipient: recipient.public_key.clone(),
    }
}

fn create_block(chain: &Blockchain, transactions: Vec<Transaction>, author: &KeyPair) -> Block {
    Block::new(
        chain.current_index() + 1,
        chain.get_current_block().hash,
        transactions,
        BlockMetadata::None,
        &author.public_key,
        &author.private_key,
    )
}

fn spend_genesis(
    chain: &Blockchain,
    claimed: &KeyPair,
    signer: &KeyPair,
    outputs: Vec<TransactionOutput>,
) -> Transaction {
    Transaction::new(
        vec![TransactionInput::new(
            chain.get_current_block().transactions[0].hash,
            0,
            &claimed.public_key,
            &signer.private_key,
            &outputs,
        )],
        outputs,
    )
}

#[test]
fn rejects_a_transaction_spending_the_output_of_another_key() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let thief = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let theft = spend_genesis(&chain, &thief, &thief, vec![pay(&thief, 100)]);

    assert!(!chain.add_transaction(theft));
}

#[test]
fn rejects_a_transaction_with_a_forged_signature() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let thief = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let theft = spend_genesis(&chain, &owner, &thief, vec![pay(&thief, 100)]);

    assert!(!chain.add_transaction(theft));
}

#[test]
fn rejects_a_block_spending_the_output_of_another_key() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let thief = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let theft = spend_genesis(&chain, &thief, &thief, vec![pay(&thief, 100)]);
    let block = create_block(&chain, vec![theft], &thief);

    assert!(!chain.add_block(block));
    assert_eq!(chain.current_index(), 0);
}

#[test]
fn rejects_a_transaction_spending_more_than_its_inputs() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let overspend = spend_genesis(&chain, &owner, &owner, vec![pay(&owner, 150)]);

    assert!(!chain.add_transaction(overspend));
}

#[test]
fn rejects_a_transaction_whose_outputs_overflow() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let overflow = spend_genesis(
        &chain,
        &owner,
        &owner,
        vec![pay(&owner, u64::MAX), pay(&owner, 2)],
    );

    assert!(!chain.add_transaction(overflow));
}

#[test]
fn rejects_a_transaction_with_a_forged_hash() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let mut transaction = spend_genesis(&chain, &owner, &owner, vec![pay(&owner, 100)]);
    transaction.hash = Hash::zero();

    assert!(!chain.add_transaction(transaction));
}

#[test]
fn rejects_a_block_whose_transaction_was_altered() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let thief = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let transaction = spend_genesis(&chain, &owner, &owner, vec![pay(&owner, 100)]);
    let mut block = create_block(&chain, vec![transaction], &owner);
    block.transactions[0].outputs[0].recipient = thief.public_key.clone();

    assert!(!chain.add_block(block));
    assert_eq!(chain.get_balance(&thief.public_key), 0);
}

#[test]
fn rejects_a_transaction_with_altered_outputs() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let thief = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let transfer = chain
        .create_transfer(&owner, &recipient.public_key, 30, 5)
        .unwrap();

    let mut outputs = transfer.outputs.clone();
    outputs[0].recipient = thief.public_key.clone();

    assert!(!chain.add_transaction(Transaction::new(transfer.inputs, outputs)));
}

#[test]
fn rejects_a_block_refused_by_the_verifier() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);
    chain.set_block_verifier(Box::new(|_, _| false));

    let block = create_block(&chain, vec![], &owner);

    assert!(!chain.add_block(block));
    assert_eq!(chain.current_index(), 0);
}

#[test]
fn keeps_a_future_block_that_spends_an_output_of_a_missing_block() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);
    let genesis_hash = chain.get_current_block().transactions[0].hash;

    let first_spend = Transaction::transfer(&[(genesis_hash, 0)], &owner, vec![pay(&owner, 100)]);
    let second_spend =
        Transaction::transfer(&[(first_spend.hash, 0)], &owner, vec![pay(&owner, 100)]);

    let first = create_block(&chain, vec![first_spend], &owner);
    let second = Block::new(
        2,
        first.hash,
        vec![second_spend],
        BlockMetadata::None,
        &owner.public_key,
        &owner.private_key,
    );

    assert!(chain.add_block(second));
    assert_eq!(chain.pending_blocks_count(), 1);

    assert!(chain.add_block(first));
    assert_eq!(chain.current_index(), 2);
}

fn create_transfer_with_fee(chain: &Blockchain, owner: &KeyPair) -> Transaction {
    spend_genesis(chain, owner, owner, vec![pay(owner, 95)])
}

#[test]
fn rejects_a_coinbase_larger_than_the_fees() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let coinbase = Transaction::coinbase(1, vec![pay(&owner, 1000)]);
    let block = create_block(&chain, vec![coinbase], &owner);

    assert!(!chain.add_block(block));
}

#[test]
fn rejects_a_coinbase_that_is_not_the_first_transaction() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let transfer = create_transfer_with_fee(&chain, &owner);
    let coinbase = Transaction::coinbase(1, vec![pay(&owner, 5)]);
    let block = create_block(&chain, vec![transfer, coinbase], &owner);

    assert!(!chain.add_block(block));
}

#[test]
fn rejects_a_coinbase_for_another_block() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let transfer = create_transfer_with_fee(&chain, &owner);
    let coinbase = Transaction::coinbase(7, vec![pay(&owner, 5)]);
    let block = create_block(&chain, vec![coinbase, transfer], &owner);

    assert!(!chain.add_block(block));
}

#[test]
fn accepts_a_coinbase_equal_to_the_fees() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);

    let transfer = create_transfer_with_fee(&chain, &owner);
    let coinbase = Transaction::coinbase(1, vec![pay(&owner, 5)]);
    let block = create_block(&chain, vec![coinbase, transfer], &owner);

    assert!(chain.add_block(block));
}

#[test]
fn limits_the_coinbase_to_the_reward_and_the_fees() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let mut chain = create_funded_chain(&owner);
    chain.set_block_reward(10);

    let too_much = Transaction::coinbase(1, vec![pay(&owner, 11)]);
    let block = create_block(&chain, vec![too_much], &owner);
    assert!(!chain.add_block(block));

    let allowed = Transaction::coinbase(1, vec![pay(&owner, 10)]);
    let block = create_block(&chain, vec![allowed], &owner);
    assert!(chain.add_block(block));
}
