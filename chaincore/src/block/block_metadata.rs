use serde::{Deserialize, Serialize};

use crate::crypto::{crypto_hasher::CryptoHash, Hash};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockMetadata {
    None,
    PoA,
}

impl BlockMetadata {
    pub fn hash(&self) -> Hash {
        match self {
            BlockMetadata::None | BlockMetadata::PoA => Hash::zero(),
        }
    }
}
