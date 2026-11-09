use std::{thread::sleep, time::Duration};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash, KeyPair},
    mempool::mempool_entry::MempoolEntry,
};

use super::consensus_algorithm::{ConsensusAlgorithm, ConsensusAlgorithmError};

pub struct DummyConsensusError;
impl ConsensusAlgorithmError for DummyConsensusError {}

pub struct DummyConsensus {
    author: KeyPair,
    step_duration: Duration,
}

impl DummyConsensus {
    pub fn new(step_duration: Duration) -> Self {
        Self {
            author: ActiveCryptoBackend::generate_keypair(),
            step_duration,
        }
    }
}

impl ConsensusAlgorithm for DummyConsensus {
    type Error = DummyConsensusError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, Self::Error> {
        let transactions = mempool_entries.into_iter().map(|entry| entry.tx).collect();

        Ok(Block::new(
            index,
            previous_block_hash,
            transactions,
            BlockMetadata::None,
            &self.author.public_key,
            &self.author.private_key,
        ))
    }

    fn verify_block(&self, block: &Block) -> bool {
        block.is_valid()
    }

    fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
        blockchain.is_initialized()
    }

    fn wait(&mut self) {
        sleep(self.step_duration);
    }
}

#[cfg(test)]
mod tests;
