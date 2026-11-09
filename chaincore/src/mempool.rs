use std::collections::HashSet;

use log::debug;
use mempool_entry::MempoolEntry;

use crate::{
    block::Block, blockchain::utxo_ref::UtxoRef, transaction::transaction_input::TransactionInput,
};

pub mod mempool_entry;

const MAX_MEMPOOL_SIZE: usize = 1024;

pub struct Mempool {
    pub entries: HashSet<MempoolEntry>,
}

impl Mempool {
    pub fn new() -> Self {
        Self {
            entries: HashSet::new(),
        }
    }

    pub fn add_entry(&mut self, entry: MempoolEntry) -> bool {
        if self.entries.len() >= MAX_MEMPOOL_SIZE {
            debug!(
                "Cannot add transaction {} to mempool: mempool size limit reached.",
                entry.tx.print_hash()
            );
            return false;
        }

        if entry.tx.is_coinbase_tx() {
            debug!(
                "Cannot add transaction {} to mempool: tx is a coinbase transaction.",
                entry.tx.print_hash()
            );

            return false;
        }

        if !entry.tx.is_valid() {
            debug!(
                "Cannot add transaction {} to mempool: tx is invalid.",
                entry.tx.print_hash()
            );

            return false;
        }

        debug!(
            "Transaction {} added to mempool, fee: {}",
            entry.tx.print_hash(),
            entry.fee
        );
        self.entries.insert(entry)
    }

    pub fn is_output_reserved(&self, input: &TransactionInput) -> bool {
        let output = UtxoRef::from_input(input);

        self.entries
            .iter()
            .flat_map(|entry| &entry.tx.inputs)
            .any(|pending| UtxoRef::from_input(pending) == output)
    }

    pub fn remove_entry(&mut self, entry: &MempoolEntry) -> bool {
        self.entries.remove(entry)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn remove_transactions_for_block(&mut self, block: &Block) {
        let tx_hashes: HashSet<_> = block.transactions.iter().map(|tx| tx.hash).collect();

        self.entries
            .retain(|entry| !tx_hashes.contains(&entry.tx.hash));
    }

    pub fn current_size(&self) -> usize {
        self.entries.len()
    }

    pub fn get_pending_entries(&self) -> Vec<MempoolEntry> {
        let mut entries_vector: Vec<_> = self.entries.iter().cloned().collect();

        entries_vector.sort_by_key(|entry| std::cmp::Reverse(entry.fee));

        entries_vector
    }
}

#[cfg(test)]
mod tests;
