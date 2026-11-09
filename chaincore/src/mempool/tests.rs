use crate::{
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend},
    init_test_logger,
    mempool::mempool_entry::MempoolEntry,
    transaction::{
        transaction_input::TransactionInput, transaction_output::TransactionOutput, Transaction,
    },
};

use super::Mempool;

#[test]
fn add_tx_to_mempool() {
    init_test_logger();
    let key_pair = ActiveCryptoBackend::generate_keypair();
    let someone_else = ActiveCryptoBackend::generate_keypair();

    let tx0 = Transaction::new(
        vec![],
        vec![TransactionOutput {
            amount: 200,
            recipient: key_pair.public_key.clone(),
        }],
    );
    let tx1 = Transaction::new(
        vec![TransactionInput::new(
            tx0.hash,
            0,
            &key_pair.public_key,
            &key_pair.private_key,
        )],
        vec![
            TransactionOutput {
                recipient: someone_else.public_key,
                amount: 20,
            },
            TransactionOutput {
                recipient: key_pair.public_key,
                amount: 179,
            },
        ],
    );

    let mut mempool = Mempool::new();
    let fee = tx0.get_output_total().unwrap() - tx1.get_output_total().unwrap();
    let entry = MempoolEntry::new(tx1, fee);

    mempool.add_entry(entry);

    assert_eq!(mempool.current_size(), 1);
}
