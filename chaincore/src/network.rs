use std::{
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use log::error;
use node::Network;
use tokio::runtime::Runtime;

use crate::{
    blockchain::Blockchain,
    crypto::{Hash, PublicKey},
};
use payment_proof::PaymentStatus;

pub mod node;
pub mod payment_proof;
pub mod swarm;

pub const INITIAL_SYNC_TIMEOUT: Duration = Duration::from_secs(5);

pub struct PaymentQuery {
    pub transaction_hash: Hash,
    pub reply: Sender<PaymentStatus>,
}

pub struct NetworkHandle {
    pub synchronized: Receiver<()>,
    pub payment_queries: Sender<PaymentQuery>,
}

pub struct NetworkSettings {
    pub listen_address: String,
    pub peers: Vec<String>,
}

pub fn start_network(
    settings: NetworkSettings,
    blockchain: Arc<Mutex<Blockchain>>,
    identity: PublicKey,
) -> NetworkHandle {
    let (synchronized, receiver) = mpsc::channel();
    let (payment_queries, query_receiver) = mpsc::channel();

    thread::spawn(move || {
        let runtime = Runtime::new().expect("Unable to start the network runtime");

        runtime.block_on(async move {
            match Network::new(settings, blockchain, identity, synchronized, query_receiver) {
                Ok(network) => network.run().await,
                Err(error) => error!("Unable to start the network: {}", error),
            }
        });
    });

    NetworkHandle {
        synchronized: receiver,
        payment_queries,
    }
}
