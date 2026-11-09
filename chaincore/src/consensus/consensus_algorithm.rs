use crate::{
    block::MAX_TRANSACTIONS_PER_BLOCK,
    mempool::{mempool_entry::MempoolEntry, Mempool},
};

pub trait ConsensusAlgorithm: Send + 'static {
    fn select_mempool_entries_for_block(&self, mempool: &Mempool) -> Vec<MempoolEntry> {
        let mut entries = mempool.get_pending_entries();

        entries.truncate(MAX_TRANSACTIONS_PER_BLOCK);

        entries
    }
}
