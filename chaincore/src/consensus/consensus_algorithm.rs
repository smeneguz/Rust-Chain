use log::error;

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

    fn verify_block_in_chain(&self, _blockchain: &Blockchain, block: &Block) -> bool {
        self.verify_block(block)
    }

    fn should_produce_block(&self, blockchain: &Blockchain) -> bool;

    fn wait(&mut self);

    fn select_mempool_entries_for_block(&self, mempool: &Mempool) -> Vec<MempoolEntry> {
        let mut entries = mempool.get_pending_entries();

        entries.truncate(MAX_TRANSACTIONS_PER_BLOCK);

        entries
    }

    fn produce_block(&self, blockchain: &mut Blockchain) {
        let entries = self.select_mempool_entries_for_block(blockchain.get_mempool());

        let block = self.create_block(
            blockchain.current_index() + 1,
            blockchain.get_current_block().hash,
            entries,
        );

        let Ok(block) = block else {
            error!("Unable to produce block!");
            return;
        };

        if !self.verify_block(&block) {
            error!("Produced block {} is invalid", block.print_hash());
            return;
        }

        blockchain.add_block(block);
    }

    fn step(&mut self, blockchain: &mut Blockchain) {
        if self.should_produce_block(blockchain) {
            self.produce_block(blockchain);
        }
    }
}
