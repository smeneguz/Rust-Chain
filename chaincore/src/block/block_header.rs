use serde::{Deserialize, Serialize};

use crate::crypto::{
    backends::ActiveCryptoBackend,
    crypto_backend::CryptoBackend,
    crypto_hasher::CryptoHash,
    serialization::{hex_hash, hex_public_key, hex_signature},
    Hash, PublicKey, Signature,
};

use super::{block_metadata::BlockMetadata, Block};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    pub index: u32,
    #[serde(with = "hex_hash")]
    pub hash: Hash,
    #[serde(with = "hex_hash")]
    pub previous_block_hash: Hash,
    #[serde(with = "hex_hash")]
    pub transactions_root: Hash,
    pub timestamp: u128,
    #[serde(with = "hex_public_key")]
    pub author: PublicKey,
    #[serde(with = "hex_signature")]
    pub signature: Signature,
    pub metadata: BlockMetadata,
}

impl BlockHeader {
    pub fn is_valid(&self) -> bool {
        let hash = Block::create_hash(
            self.index,
            self.previous_block_hash,
            self.transactions_root,
            self.timestamp,
            &self.author,
            &self.metadata,
        );

        hash == self.hash
            && self.metadata.is_met_by(&self.hash)
            && ActiveCryptoBackend::verify(self.hash.as_bytes(), &self.signature, &self.author)
    }
}
