use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
};

use consensus_algorithm::ConsensusAlgorithm;
use log::{debug, info};

use crate::blockchain::Blockchain;

pub mod consensus_algorithm;
pub mod dummy_consensus;
pub mod proof_of_authority;
pub mod proof_of_work;

pub struct Consensus {
    thread_handler: Option<JoinHandle<()>>,
    is_running_flag: Arc<AtomicBool>,
}

impl Consensus {
    pub fn new() -> Self {
        Self {
            thread_handler: None,
            is_running_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running_flag.load(Ordering::Acquire)
    }

    pub fn stop_consensus(&mut self) {
        self.is_running_flag.store(false, Ordering::Release);

        let Some(handler) = self.thread_handler.take() else {
            debug!("Block production already stopped");
            return;
        };

        let Ok(_result) = handler.join() else {
            panic!("Unable to stop block production thread, aborting!");
        };

        info!("Block production stopped successfully");
    }

    pub fn start_consensus(
        &mut self,
        consensus_algorithm: impl ConsensusAlgorithm,
        blockchain: Arc<Mutex<Blockchain>>,
    ) {
        let blockchain_local = Arc::clone(&blockchain);
        let is_running_flag_local = Arc::clone(&self.is_running_flag);

        self.is_running_flag.store(true, Ordering::Release);

        let handler = thread::spawn(move || {
            let mut consensus_algorithm = consensus_algorithm;
            while is_running_flag_local.load(Ordering::Acquire) {
                {
                    let mut blockchain = blockchain_local.lock().unwrap();

                    consensus_algorithm.step(&mut blockchain);
                }

                consensus_algorithm.wait();
            }
        });

        self.thread_handler = Some(handler);
    }
}

#[cfg(test)]
mod tests;
