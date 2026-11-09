use std::{
    net::TcpListener,
    sync::{
        mpsc::{self, Receiver},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

use tokio::time::sleep;

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    consensus::{
        consensus_algorithm::ConsensusAlgorithm,
        proof_of_work::{ProofOfWork, ProofOfWorkSettings},
    },
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, KeyPair},
    network::{payment_proof::PaymentStatus, NetworkSettings, PaymentQuery},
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

fn start_node(
    listen_address: &str,
    peers: Vec<String>,
    chain: &Arc<Mutex<Blockchain>>,
    identity: &KeyPair,
) -> Receiver<()> {
    let settings = NetworkSettings {
        listen_address: String::from(listen_address),
        peers,
    };
    let (synchronized, receiver) = mpsc::channel();
    let (_, payment_queries) = mpsc::channel();
    let network = Network::new(
        settings,
        Arc::clone(chain),
        identity.public_key.clone(),
        synchronized,
        payment_queries,
    )
    .unwrap();

    tokio::spawn(network.run());

    receiver
}

async fn wait_until(mut condition: impl FnMut() -> bool) -> bool {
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

    start_node(&address, vec![], &first, &owner);
    start_node(&free_address(), vec![address], &second, &recipient);

    {
        let mut chain = first.lock().unwrap();
        let transfer = chain
            .create_transfer(&owner, &recipient.public_key, 30, 5)
            .unwrap();
        assert!(chain.add_transaction(transfer));
    }

    assert!(wait_until(|| second.lock().unwrap().get_mempool_length() == 1).await);
}

fn add_block(chain: &Arc<Mutex<Blockchain>>, author: &KeyPair) {
    let mut chain = chain.lock().unwrap();
    let block = Block::new(
        chain.current_index() + 1,
        chain.get_current_block().hash,
        vec![],
        BlockMetadata::PoA,
        &author.public_key,
        &author.private_key,
    );

    assert!(chain.add_block(block));
}

#[tokio::test]
async fn propagates_a_produced_block_to_a_peer() {
    let producer = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&producer);
    let second = create_chain(&producer);
    let address = free_address();

    start_node(&address, vec![], &first, &producer);
    start_node(&free_address(), vec![address], &second, &other);

    add_block(&first, &producer);

    assert!(wait_until(|| second.lock().unwrap().current_index() == 1).await);
}

#[tokio::test]
async fn synchronizes_the_chain_when_connecting_to_a_peer() {
    let producer = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&producer);
    let second = create_chain(&producer);
    let address = free_address();

    for _ in 0..3 {
        add_block(&first, &producer);
    }

    start_node(&address, vec![], &first, &producer);
    start_node(&free_address(), vec![address], &second, &other);

    assert!(wait_until(|| second.lock().unwrap().current_index() == 3).await);
}

#[tokio::test]
async fn signals_the_synchronization_after_applying_the_blocks() {
    let producer = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&producer);
    let second = create_chain(&producer);
    let address = free_address();

    for _ in 0..3 {
        add_block(&first, &producer);
    }

    start_node(&address, vec![], &first, &producer);
    let synchronized = start_node(&free_address(), vec![address], &second, &other);

    assert!(wait_until(|| synchronized.try_recv().is_ok()).await);
    assert_eq!(second.lock().unwrap().current_index(), 3);
}

fn add_mined_block(chain: &Arc<Mutex<Blockchain>>, miner: &KeyPair) {
    let mut chain = chain.lock().unwrap();
    chain.set_block_reward(50);

    let settings = ProofOfWorkSettings {
        initial_difficulty: 4,
        block_reward: 50,
        target_block_time: Duration::from_millis(1000),
        adjustment_interval: 1000,
    };

    let block = ProofOfWork::new(miner.clone(), settings)
        .create_block(
            chain.current_index() + 1,
            chain.get_current_block().hash,
            vec![],
        )
        .unwrap();

    assert!(chain.add_block(block));
}

#[tokio::test]
async fn adopts_the_heavier_chain_of_a_peer() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let first_miner = ActiveCryptoBackend::generate_keypair();
    let second_miner = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&owner);
    let second = create_chain(&owner);
    let address = free_address();

    for _ in 0..3 {
        add_mined_block(&first, &first_miner);
    }

    add_mined_block(&second, &second_miner);

    start_node(&address, vec![], &first, &first_miner);
    start_node(&free_address(), vec![address], &second, &second_miner);

    let tip = first.lock().unwrap().get_current_block().hash;

    assert!(wait_until(|| second.lock().unwrap().get_current_block().hash == tip).await);
    assert_eq!(
        second.lock().unwrap().get_balance(&second_miner.public_key),
        0
    );
}

#[tokio::test]
async fn confirms_a_payment_through_a_peer() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let other = ActiveCryptoBackend::generate_keypair();
    let first = create_chain(&owner);
    let second = create_chain(&owner);
    let address = free_address();

    let transaction_hash = {
        let mut chain = first.lock().unwrap();
        let transfer = chain
            .create_transfer(&owner, &other.public_key, 30, 5)
            .unwrap();
        let hash = transfer.hash;
        let block = Block::new(
            1,
            chain.get_current_block().hash,
            vec![transfer],
            BlockMetadata::None,
            &owner.public_key,
            &owner.private_key,
        );

        assert!(chain.add_block(block));

        hash
    };

    start_node(&address, vec![], &first, &owner);

    let (synchronized, receiver) = mpsc::channel();
    let (queries, query_receiver) = mpsc::channel();
    let network = Network::new(
        NetworkSettings {
            listen_address: free_address(),
            peers: vec![address],
        },
        Arc::clone(&second),
        other.public_key.clone(),
        synchronized,
        query_receiver,
    )
    .unwrap();

    tokio::spawn(network.run());

    assert!(wait_until(|| receiver.try_recv().is_ok()).await);

    let (reply, status) = mpsc::channel();
    queries
        .send(PaymentQuery {
            transaction_hash,
            reply,
        })
        .unwrap();

    assert!(
        wait_until(|| {
            match status.try_recv() {
                Ok(value) => {
                    assert_eq!(value, PaymentStatus::Confirmed { confirmations: 0 });
                    true
                }
                Err(_) => false,
            }
        })
        .await
    );
}
