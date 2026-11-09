use std::{
    collections::HashSet,
    time::{SystemTime, UNIX_EPOCH},
};

use block_header::BlockHeader;
use block_metadata::BlockMetadata;
use merkle::merkle_root;
use serde::{Deserialize, Serialize};

use crate::{
    blockchain::utxo_ref::UtxoRef,
    crypto::{
        backends::ActiveCryptoBackend,
        crypto_backend::{CryptoBackend, CryptoKey},
        crypto_hasher::{CryptoHash, CryptoHasher},
        hashers::ActiveCryptoHasher,
        serialization::{hex_hash, hex_public_key, hex_signature},
        Hash, PrivateKey, PublicKey, Signature,
    },
    transaction::Transaction,
};

pub mod block_header;
pub mod block_metadata;
pub mod merkle;

pub const MAX_TRANSACTIONS_PER_BLOCK: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Block {
    pub index: u32,
    #[serde(with = "hex_hash")]
    pub hash: Hash,
    #[serde(with = "hex_hash")]
    pub previous_block_hash: Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction>,
    #[serde(with = "hex_public_key")]
    pub author: PublicKey,
    #[serde(with = "hex_signature")]
    pub signature: Signature,
    pub metadata: BlockMetadata,
}

impl Block {
    pub fn compute_transactions_root(transactions: &[Transaction]) -> Hash {
        let hashes: Vec<Hash> = transactions.iter().map(|tx| tx.hash).collect();

        merkle_root(&hashes)
    }

    pub(crate) fn create_hash(
        index: u32,
        previous_block_hash: Hash,
        transactions_root: Hash,
        timestamp: u128,
        author: &PublicKey,
        metadata: &BlockMetadata,
    ) -> Hash {
        let mut hasher = ActiveCryptoHasher::new();

        hasher.update(&index.to_le_bytes());
        hasher.update(&previous_block_hash.as_bytes());
        hasher.update(&timestamp.to_le_bytes());
        hasher.update(&author.to_bytes());
        hasher.update(&metadata.hash().as_bytes());
        hasher.update(&transactions_root.as_bytes());

        hasher.finalize()
    }

    fn hash(&self) -> Hash {
        Self::create_hash(
            self.index,
            self.previous_block_hash,
            Self::compute_transactions_root(&self.transactions),
            self.timestamp,
            &self.author,
            &self.metadata,
        )
    }

    fn is_hash_valid(&self) -> bool {
        self.hash == Self::hash(self)
    }

    fn has_no_duplicate_transactions(&self) -> bool {
        let mut seen = HashSet::new();
        for tx in &self.transactions {
            if !seen.insert(tx.hash) {
                return false;
            }
        }

        true
    }

    fn has_no_duplicate_inputs(&self) -> bool {
        let mut seen = HashSet::new();
        for tx in &self.transactions {
            for input in &tx.inputs {
                if !seen.insert(UtxoRef {
                    output_index: input.output_index,
                    transaction_hash: input.previous_tx_hash,
                }) {
                    return false;
                }
            }
        }

        true
    }

    fn has_multiple_coinbase_transactions(&self) -> bool {
        self.transactions
            .iter()
            .filter(|tx| tx.is_coinbase_tx())
            .count()
            > 1
    }

    fn has_no_invalid_transactions(&self) -> bool {
        for tx in &self.transactions {
            if !tx.is_valid() {
                return false;
            }
        }

        if self.has_multiple_coinbase_transactions() {
            return false;
        }

        return true;
    }

    fn has_valid_signature(&self) -> bool {
        ActiveCryptoBackend::verify(&self.hash.as_bytes(), &self.signature, &self.author)
    }

    pub fn is_valid(&self) -> bool {
        if !self.is_hash_valid() {
            return false;
        }

        if !self.has_valid_signature() {
            return false;
        }

        if !self.has_no_invalid_transactions() {
            return false;
        }

        if !self.has_no_duplicate_transactions() {
            return false;
        }

        if !self.has_no_duplicate_inputs() {
            return false;
        }

        return true;
    }

    pub fn has_required_work(&self) -> bool {
        self.metadata.is_met_by(&self.hash)
    }

    pub fn header(&self) -> BlockHeader {
        BlockHeader {
            index: self.index,
            hash: self.hash,
            previous_block_hash: self.previous_block_hash,
            transactions_root: Self::compute_transactions_root(&self.transactions),
            timestamp: self.timestamp,
            author: self.author.clone(),
            signature: self.signature.clone(),
            metadata: self.metadata.clone(),
        }
    }

    pub fn is_genesis_block(&self) -> bool {
        return self.index == 0 && self.previous_block_hash == Hash::zero();
    }

    pub fn get_coinbase_transaction(&self) -> Option<&Transaction> {
        self.transactions.first().filter(|tx| tx.is_coinbase_tx())
    }

    pub fn print_hash(&self) -> String {
        hex::encode(self.hash.as_bytes())
    }

    pub fn print_previous_block_hash(&self) -> String {
        hex::encode(self.previous_block_hash.as_bytes())
    }

    pub fn new(
        index: u32,
        previous_block_hash: Hash,
        transactions: Vec<Transaction>,
        metadata: BlockMetadata,
        author: &PublicKey,
        private_key: &PrivateKey,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        Self::with_timestamp(
            index,
            previous_block_hash,
            transactions,
            timestamp,
            metadata,
            author,
            private_key,
        )
    }

    pub fn genesis(
        transactions: Vec<Transaction>,
        timestamp: u128,
        author: &PublicKey,
        private_key: &PrivateKey,
    ) -> Self {
        Self::with_timestamp(
            0,
            Hash::zero(),
            transactions,
            timestamp,
            BlockMetadata::None,
            author,
            private_key,
        )
    }

    pub(crate) fn with_timestamp(
        index: u32,
        previous_block_hash: Hash,
        transactions: Vec<Transaction>,
        timestamp: u128,
        metadata: BlockMetadata,
        author: &PublicKey,
        private_key: &PrivateKey,
    ) -> Self {
        let hash = Self::create_hash(
            index,
            previous_block_hash,
            Self::compute_transactions_root(&transactions),
            timestamp,
            &author,
            &metadata,
        );

        let signature = ActiveCryptoBackend::sign(&hash.as_bytes(), &private_key);

        Block {
            index,
            hash,
            timestamp,
            previous_block_hash,
            transactions,
            author: author.clone(),
            signature,
            metadata,
        }
    }
}

#[cfg(test)]
mod tests;
