use std::{
    sync::{
        mpsc::{self, Receiver},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use log::error;
use node::Network;
use tokio::runtime::Runtime;

use crate::{blockchain::Blockchain, crypto::PublicKey};

pub mod node;
pub mod payment_proof;
pub mod swarm;

pub const INITIAL_SYNC_TIMEOUT: Duration = Duration::from_secs(5);

pub struct NetworkSettings {
    pub listen_address: String,
    pub peers: Vec<String>,
}

pub fn start_network(
    settings: NetworkSettings,
    blockchain: Arc<Mutex<Blockchain>>,
    identity: PublicKey,
) -> Receiver<()> {
    let (synchronized, receiver) = mpsc::channel();

    thread::spawn(move || {
        let runtime = Runtime::new().expect("Unable to start the network runtime");

        runtime.block_on(async move {
            match Network::new(settings, blockchain, identity, synchronized) {
                Ok(network) => network.run().await,
                Err(error) => error!("Unable to start the network: {}", error),
            }
        });
    });

    receiver
}
