use std::{
    thread::sleep,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    crypto::{crypto_hasher::CryptoHash, Hash, KeyPair, PublicKey},
    mempool::mempool_entry::MempoolEntry,
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::consensus_algorithm::{ConsensusAlgorithm, ConsensusAlgorithmError};

const WAIT_BETWEEN_STEPS: Duration = Duration::from_millis(1);
const ATTEMPTS_PER_STEP: u64 = 1_000;

#[derive(Debug)]
pub struct ProofOfWorkError;
impl ConsensusAlgorithmError for ProofOfWorkError {}

#[derive(Clone, Copy)]
pub struct ProofOfWorkSettings {
    pub initial_difficulty: u32,
    pub block_reward: u64,
}

pub fn leading_zero_bits(bytes: &[u8]) -> u32 {
    let mut total = 0;

    for byte in bytes {
        total += byte.leading_zeros();

        if *byte != 0 {
            break;
        }
    }

    total
}

#[derive(Clone)]
struct Candidate {
    index: u32,
    previous_block_hash: Hash,
    transactions: Vec<Transaction>,
    timestamp: u128,
    difficulty: u32,
    nonce: u64,
}

impl Candidate {
    fn metadata(&self) -> BlockMetadata {
        BlockMetadata::PoW {
            difficulty: self.difficulty,
            nonce: self.nonce,
        }
    }

    fn search(&mut self, author: &PublicKey, attempts: u64) -> bool {
        for _ in 0..attempts {
            let hash = Block::create_hash(
                self.index,
                self.previous_block_hash,
                &self.transactions,
                self.timestamp,
                author,
                &self.metadata(),
            );

            if leading_zero_bits(hash.as_bytes()) >= self.difficulty {
                return true;
            }

            self.nonce = self.nonce.wrapping_add(1);
        }

        false
    }

    fn into_block(self, author: &KeyPair) -> Block {
        let metadata = self.metadata();

        Block::with_timestamp(
            self.index,
            self.previous_block_hash,
            self.transactions,
            self.timestamp,
            metadata,
            &author.public_key,
            &author.private_key,
        )
    }
}

#[derive(Clone)]
pub struct ProofOfWork {
    author: KeyPair,
    settings: ProofOfWorkSettings,
    candidate: Option<Candidate>,
}

impl ProofOfWork {
    pub fn new(author: KeyPair, settings: ProofOfWorkSettings) -> Self {
        Self {
            author,
            settings,
            candidate: None,
        }
    }

    pub fn block_reward(&self) -> u64 {
        self.settings.block_reward
    }

    fn build_candidate(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Candidate {
        let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
        let mut transactions = vec![Transaction::coinbase(
            index,
            vec![TransactionOutput {
                recipient: self.author.public_key.clone(),
                amount: self.settings.block_reward + fees,
            }],
        )];

        transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));

        Candidate {
            index,
            previous_block_hash,
            transactions,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis(),
            difficulty: self.settings.initial_difficulty,
            nonce: 0,
        }
    }
}

impl ConsensusAlgorithm for ProofOfWork {
    type Error = ProofOfWorkError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, Self::Error> {
        let mut candidate = self.build_candidate(index, previous_block_hash, mempool_entries);

        candidate.search(&self.author.public_key, u64::MAX);

        Ok(candidate.into_block(&self.author))
    }

    fn verify_block(&self, block: &Block) -> bool {
        let BlockMetadata::PoW { difficulty, .. } = block.metadata else {
            return false;
        };

        block.is_valid() && leading_zero_bits(block.hash.as_bytes()) >= difficulty
    }

    fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
        blockchain.is_initialized()
    }

    fn wait(&mut self) {
        sleep(WAIT_BETWEEN_STEPS);
    }

    fn step(&mut self, blockchain: &mut Blockchain) {
        if !self.should_produce_block(blockchain) {
            return;
        }

        let tip = blockchain.get_current_block().hash;

        let mut candidate = match self.candidate.take() {
            Some(candidate) if candidate.previous_block_hash == tip => candidate,
            _ => {
                let entries = self.select_mempool_entries_for_block(blockchain.get_mempool());

                self.build_candidate(blockchain.current_index() + 1, tip, entries)
            }
        };

        if !candidate.search(&self.author.public_key, ATTEMPTS_PER_STEP) {
            self.candidate = Some(candidate);
            return;
        }

        let block = candidate.into_block(&self.author);

        if self.verify_block(&block) {
            blockchain.add_block(block);
        }
    }
}

#[cfg(test)]
mod tests;
