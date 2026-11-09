use serde::{Deserialize, Serialize};

use crate::crypto::{
    backends::ActiveCryptoBackend,
    crypto_backend::{CryptoBackend, CryptoKey},
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    serialization::{hex_hash, hex_public_key, hex_signature},
    Hash, PrivateKey, PublicKey, Signature,
};

use super::transaction_output::TransactionOutput;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransactionInput {
    #[serde(with = "hex_hash")]
    pub previous_tx_hash: Hash,
    pub output_index: u32,
    #[serde(with = "hex_signature")]
    pub signature: Signature,
    #[serde(with = "hex_public_key")]
    pub public_key: PublicKey,
}

impl TransactionInput {
    fn create_hash(
        output_index: u32,
        previous_tx_hash: Hash,
        public_key: &PublicKey,
        outputs: &[TransactionOutput],
    ) -> Hash {
        let mut hasher = ActiveCryptoHasher::new();

        hasher.update(&output_index.to_le_bytes());
        hasher.update(&previous_tx_hash.as_bytes());
        hasher.update(&public_key.to_bytes());

        for output in outputs {
            hasher.update(&output.amount.to_le_bytes());
            hasher.update(&output.recipient.to_bytes());
        }

        hasher.finalize().into()
    }

    fn hash(&self, outputs: &[TransactionOutput]) -> Hash {
        Self::create_hash(
            self.output_index,
            self.previous_tx_hash,
            &self.public_key,
            outputs,
        )
    }

    pub fn new(
        tx_hash: Hash,
        output_index: u32,
        public_key: &PublicKey,
        private_key: &PrivateKey,
        outputs: &[TransactionOutput],
    ) -> Self {
        let hash = Self::create_hash(output_index, tx_hash, &public_key, outputs);
        let signature = ActiveCryptoBackend::sign(&hash.as_bytes(), &private_key);

        let input = TransactionInput {
            previous_tx_hash: tx_hash,
            output_index,
            public_key: public_key.clone(),
            signature,
        };

        input
    }

    pub fn verify(&self, public_key: &PublicKey, outputs: &[TransactionOutput]) -> bool {
        let hash = self.hash(outputs);
        ActiveCryptoBackend::verify(&hash.as_bytes(), &self.signature, public_key)
    }
}
