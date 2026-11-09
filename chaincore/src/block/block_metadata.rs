use serde::{Deserialize, Serialize};

use crate::{
    consensus::proof_of_work::leading_zero_bits,
    crypto::{
        crypto_hasher::{CryptoHash, CryptoHasher},
        hashers::ActiveCryptoHasher,
        Hash,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockMetadata {
    None,
    PoA,
    PoW { difficulty: u32, nonce: u64 },
}

impl BlockMetadata {
    pub fn work(&self) -> u128 {
        match self {
            BlockMetadata::PoW { difficulty, .. } => {
                1u128.checked_shl(*difficulty).unwrap_or(u128::MAX)
            }
            BlockMetadata::None | BlockMetadata::PoA => 0,
        }
    }

    pub fn is_met_by(&self, hash: &Hash) -> bool {
        match self {
            BlockMetadata::PoW { difficulty, .. } => {
                leading_zero_bits(hash.as_bytes()) >= *difficulty
            }
            BlockMetadata::None | BlockMetadata::PoA => true,
        }
    }

    pub fn hash(&self) -> Hash {
        match self {
            BlockMetadata::None | BlockMetadata::PoA => Hash::zero(),
            BlockMetadata::PoW { difficulty, nonce } => {
                let mut hasher = ActiveCryptoHasher::new();

                hasher.update(&difficulty.to_le_bytes());
                hasher.update(&nonce.to_le_bytes());

                hasher.finalize()
            }
        }
    }
}
