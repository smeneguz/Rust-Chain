use std::{
    sync::{Arc, Mutex},
    thread,
};

use log::error;
use node::Network;
use tokio::runtime::Runtime;

use crate::blockchain::Blockchain;

pub mod node;
pub mod swarm;

pub struct NetworkSettings {
    pub listen_address: String,
    pub peers: Vec<String>,
}

pub fn start_network(settings: NetworkSettings, blockchain: Arc<Mutex<Blockchain>>) {
    thread::spawn(move || {
        let runtime = Runtime::new().expect("Unable to start the network runtime");

        runtime.block_on(async move {
            match Network::new(settings, blockchain) {
                Ok(network) => network.run().await,
                Err(error) => error!("Unable to start the network: {}", error),
            }
        });
    });
}
