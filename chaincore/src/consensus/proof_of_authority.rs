use std::{
    thread::sleep,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use error::ProofOfAuthorityError;
use log::{error, warn};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    crypto::{
        backends::ActiveCryptoBackend,
        crypto_backend::{CryptoBackend, CryptoKey},
        crypto_hasher::CryptoHash,
        Hash, KeyPair, PublicKey,
    },
    mempool::mempool_entry::MempoolEntry,
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::consensus_algorithm::ConsensusAlgorithm;

pub mod error;

const POLLS_PER_BLOCK_TIME: u32 = 10;

#[derive(Clone)]
pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
    signer: Option<KeyPair>,
    block_time: Duration,
}

impl ConsensusAlgorithm for ProofOfAuthority {
    type Error = ProofOfAuthorityError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, ProofOfAuthorityError> {
        let Some(signer) = &self.signer else {
            return Err(ProofOfAuthorityError::MissingSigner);
        };

        let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
        let mut transactions = Vec::new();

        if fees > 0 {
            transactions.push(Transaction::coinbase(
                index,
                vec![TransactionOutput {
                    recipient: signer.public_key.clone(),
                    amount: fees,
                }],
            ));
        }

        transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));

        Ok(Block::new(
            index,
            previous_block_hash,
            transactions,
            BlockMetadata::PoA,
            &signer.public_key,
            &signer.private_key,
        ))
    }

    fn verify_block(&self, block: &Block) -> bool {
        let public_key = &block.author;

        if !self.is_signer_valid(public_key) {
            warn!(
                "Block {} was signed by an invalid author",
                block.print_hash()
            );
            return false;
        }

        if self.expected_signer(block.index) != Some(public_key) {
            warn!(
                "Block {} was signed by a validator out of turn",
                block.print_hash()
            );
            return false;
        }

        ActiveCryptoBackend::verify(&block.hash.as_bytes(), &block.signature, &public_key)
    }

    fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
        let Some(signer) = &self.signer else {
            return false;
        };

        if !blockchain.is_initialized() {
            return false;
        }

        if self.expected_signer(blockchain.current_index() + 1) != Some(&signer.public_key) {
            return false;
        }

        self.has_block_time_elapsed(blockchain.get_current_block().timestamp)
    }

    fn wait(&mut self) {
        sleep(self.block_time / POLLS_PER_BLOCK_TIME);
    }
}

impl ProofOfAuthority {
    pub fn new(block_time: Duration) -> Self {
        ProofOfAuthority {
            authorized_signers: Vec::new(),
            signer: None,
            block_time,
        }
    }

    fn has_block_time_elapsed(&self, last_block_timestamp: u128) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        now.saturating_sub(last_block_timestamp) >= self.block_time.as_millis()
    }

    pub fn set_signer(&mut self, key_pair: &KeyPair) -> bool {
        if !self.is_signer_valid(&key_pair.public_key) {
            error!(
                "Author {} is not authorized to sign blocks",
                hex::encode(key_pair.public_key.to_bytes())
            );
            return false;
        }

        self.signer = Some(key_pair.clone());
        true
    }

    fn find_signer(&self, signer: &PublicKey) -> Result<usize, usize> {
        self.authorized_signers
            .binary_search_by_key(&signer.to_bytes(), |s| s.to_bytes())
    }

    pub fn add_signer(&mut self, signer: &PublicKey) -> bool {
        match self.find_signer(signer) {
            Ok(_) => false,
            Err(position) => {
                self.authorized_signers.insert(position, signer.clone());
                true
            }
        }
    }

    pub fn remove_signer(&mut self, signer: PublicKey) -> bool {
        match self.find_signer(&signer) {
            Ok(position) => {
                self.authorized_signers.remove(position);
                true
            }
            Err(_) => false,
        }
    }

    pub fn is_signer_valid(&self, signer: &PublicKey) -> bool {
        self.find_signer(signer).is_ok()
    }

    pub fn signers(&self) -> &[PublicKey] {
        &self.authorized_signers
    }

    pub fn expected_signer(&self, block_index: u32) -> Option<&PublicKey> {
        if self.authorized_signers.is_empty() {
            return None;
        }

        let position = block_index as usize % self.authorized_signers.len();

        self.authorized_signers.get(position)
    }
}

#[cfg(test)]
mod tests;
