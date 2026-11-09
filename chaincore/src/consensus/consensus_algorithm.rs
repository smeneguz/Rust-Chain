use crate::{
    block::{Block, MAX_TRANSACTIONS_PER_BLOCK},
    blockchain::Blockchain,
    crypto::Hash,
    mempool::{mempool_entry::MempoolEntry, Mempool},
};

pub trait ConsensusAlgorithmError {}

pub trait ConsensusAlgorithm: Send + 'static {
    type Error: ConsensusAlgorithmError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, Self::Error>;

    fn verify_block(&self, block: &Block) -> bool;

    fn should_produce_block(&self, blockchain: &Blockchain) -> bool;

    fn wait(&mut self);

    fn select_mempool_entries_for_block(&self, mempool: &Mempool) -> Vec<MempoolEntry> {
        let mut entries = mempool.get_pending_entries();

        entries.truncate(MAX_TRANSACTIONS_PER_BLOCK);

        entries
    }
}
