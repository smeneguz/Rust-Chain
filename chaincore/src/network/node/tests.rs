use std::{
    net::TcpListener,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use tokio::time::sleep;

use crate::{
    block::Block,
    blockchain::Blockchain,
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, KeyPair},
    network::NetworkSettings,
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::Network;

fn free_address() -> String {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();

    format!("/ip4/127.0.0.1/tcp/{}", port)
}

fn create_chain(owner: &KeyPair) -> Arc<Mutex<Blockchain>> {
    Arc::new(Mutex::new(Blockchain::from_genesis(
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
    )))
}

fn start_node(listen_address: &str, peers: Vec<String>, chain: &Arc<Mutex<Blockchain>>) {
    let settings = NetworkSettings {
        listen_address: String::from(listen_address),
        peers,
    };
    let network = Network::new(settings, Arc::clone(chain)).unwrap();

    tokio::spawn(network.run());
}

async fn wait_until(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);

    while Instant::now() < deadline {
        if condition() {
            return true;
        }

        sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn propagates_a_transaction_to_a_peer() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let recipient = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&owner);
    let second = create_chain(&owner);
    let address = free_address();

    start_node(&address, vec![], &first);
    start_node(&free_address(), vec![address], &second);

    {
        let mut chain = first.lock().unwrap();
        let transfer = chain
            .create_transfer(&owner, &recipient.public_key, 30, 5)
            .unwrap();
        assert!(chain.add_transaction(transfer));
    }

    assert!(wait_until(|| second.lock().unwrap().get_mempool_length() == 1).await);
}
