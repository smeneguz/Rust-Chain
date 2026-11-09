use crate::crypto::{
    backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash, Hash,
};

use super::{
    transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
};

#[test]
fn create_coinbase_transaction() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let output = TransactionOutput {
        amount: 200,
        recipient: key_pair.public_key,
    };

    let tx = Transaction::new(vec![], vec![output]);

    assert_eq!(tx.inputs.len(), 0);
    assert_eq!(tx.outputs.len(), 1);
    assert_ne!(tx.hash, Hash::zero());
}

#[test]
fn spend_coinbase_transaction() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let someone_else = ActiveCryptoBackend::generate_keypair();

    let sender = key_pair.public_key;
    let output = TransactionOutput {
        amount: 200,
        recipient: sender.clone(),
    };

    let tx0 = Transaction::new(vec![], vec![output]);

    let recipient = someone_else.public_key.clone();
    let input = TransactionInput::new(tx0.hash, 0, &sender, &key_pair.private_key);
    assert_eq!(input.verify(&sender), true);

    let output1 = TransactionOutput {
        amount: 5,
        recipient,
    };
    let output2: TransactionOutput = TransactionOutput {
        amount: 195,
        recipient: sender,
    };

    let tx1 = Transaction::new(vec![input], vec![output1, output2]);

    assert_eq!(tx1.inputs.len(), 1);
    assert_eq!(tx1.outputs.len(), 2);
    assert_ne!(tx1.hash, tx0.hash);
}

#[test]
fn coinbase_hash_depends_on_the_block_index() {
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let output = TransactionOutput {
        amount: 5,
        recipient: key_pair.public_key,
    };

    let first = Transaction::coinbase(1, vec![output.clone()]);
    let second = Transaction::coinbase(2, vec![output]);

    assert!(first.is_coinbase_tx());
    assert_ne!(first.hash, second.hash);
}

fn create_transfer_transaction() -> Transaction {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    Transaction::new(
        vec![TransactionInput::new(
            Hash::zero(),
            0,
            &key_pair.public_key,
            &key_pair.private_key,
        )],
        vec![TransactionOutput {
            amount: 10,
            recipient: key_pair.public_key.clone(),
        }],
    )
}

#[test]
fn transaction_survives_the_json_round_trip() {
    let transaction = create_transfer_transaction();

    let json = serde_json::to_string(&transaction).unwrap();

    assert_eq!(
        serde_json::from_str::<Transaction>(&json).unwrap(),
        transaction
    );
}

#[test]
fn transaction_json_encodes_the_hash_as_hex() {
    let transaction = create_transfer_transaction();

    let value = serde_json::to_value(&transaction).unwrap();

    assert_eq!(value["hash"], transaction.print_hash());
}

#[test]
fn transaction_json_rejects_a_hash_of_the_wrong_length() {
    let mut value = serde_json::to_value(create_transfer_transaction()).unwrap();
    value["hash"] = serde_json::json!("abcd");

    assert!(serde_json::from_value::<Transaction>(value).is_err());
}
