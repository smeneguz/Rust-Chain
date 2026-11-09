use std::time::{SystemTime, UNIX_EPOCH};

use crate::transaction::Transaction;
#[derive(Clone, Hash, PartialEq, Eq)]
pub struct MempoolEntry {
    pub tx: Transaction,
    pub fee: u64,
    pub timestamp: u128,
}

impl MempoolEntry {
    pub fn new(tx: Transaction, fee: u64) -> Self {
        MempoolEntry {
            tx,
            fee,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        }
    }
}
