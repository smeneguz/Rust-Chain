use crate::crypto::{crypto_hasher::CryptoHash, Hash};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BlockMetadata {
    None,
}

impl BlockMetadata {
    pub fn hash(&self) -> Hash {
        match self {
            BlockMetadata::None => Hash::zero(),
        }
    }
}
