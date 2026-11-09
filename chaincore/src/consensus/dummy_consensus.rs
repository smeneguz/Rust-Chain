use crate::{
    block::{block_metadata::BlockMetadata, Block},
    crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, Hash, KeyPair},
    mempool::mempool_entry::MempoolEntry,
};

use super::consensus_algorithm::{ConsensusAlgorithm, ConsensusAlgorithmError};

pub struct DummyConsensusError;
impl ConsensusAlgorithmError for DummyConsensusError {}

pub struct DummyConsensus {
    author: KeyPair,
}

impl DummyConsensus {
    pub fn new() -> Self {
        Self {
            author: ActiveCryptoBackend::generate_keypair(),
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
}

#[cfg(test)]
mod tests;
