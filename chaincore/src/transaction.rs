pub mod transaction_input;
pub mod transaction_output;

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use transaction_input::TransactionInput;
use transaction_output::TransactionOutput;

use crate::{
    blockchain::utxo_ref::UtxoRef,
    crypto::{
        crypto_backend::{CryptoKey, CryptoSignature},
        crypto_hasher::{CryptoHash, CryptoHasher},
        hashers::ActiveCryptoHasher,
        serialization::hex_hash,
        Hash, KeyPair,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(with = "hex_hash")]
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub coinbase_block_index: Option<u32>,
}

impl Transaction {
    fn has_no_duplicate_inputs(&self) -> bool {
        let mut seen = HashSet::new();
        for input in &self.inputs {
            if !seen.insert(UtxoRef {
                output_index: input.output_index,
                transaction_hash: input.previous_tx_hash,
            }) {
                return false;
            }
        }

        true
    }

    pub fn is_coinbase_tx(&self) -> bool {
        return self.inputs.len() == 0;
    }

    pub fn is_valid(&self) -> bool {
        self.hash == Self::create_hash(&self.inputs, &self.outputs, self.coinbase_block_index)
            && self.has_no_duplicate_inputs()
    }

    pub fn get_output_total(&self) -> Option<u64> {
        self.outputs
            .iter()
            .try_fold(0u64, |total, output| total.checked_add(output.amount))
    }

    fn create_hash(
        inputs: &Vec<TransactionInput>,
        outputs: &Vec<TransactionOutput>,
        coinbase_block_index: Option<u32>,
    ) -> Hash {
        let mut hasher = ActiveCryptoHasher::new();

        for input in inputs {
            hasher.update(&input.output_index.to_le_bytes());
            hasher.update(&input.previous_tx_hash.as_bytes());
            hasher.update(&input.public_key.to_bytes());
            hasher.update(&input.signature.to_bytes());
        }

        for output in outputs {
            hasher.update(&output.amount.to_le_bytes());
            hasher.update(&output.recipient.to_bytes());
        }

        if let Some(block_index) = coinbase_block_index {
            hasher.update(&block_index.to_le_bytes());
        }

        hasher.finalize().into()
    }

    pub fn print_hash(&self) -> String {
        hex::encode(self.hash.as_bytes())
    }

    pub fn new(inputs: Vec<TransactionInput>, outputs: Vec<TransactionOutput>) -> Self {
        Transaction {
            hash: Self::create_hash(&inputs, &outputs, None),
            inputs: inputs,
            outputs: outputs,
            coinbase_block_index: None,
        }
    }

    pub fn transfer(
        spent: &[(Hash, u32)],
        sender: &KeyPair,
        outputs: Vec<TransactionOutput>,
    ) -> Self {
        let inputs = spent
            .iter()
            .map(|(hash, index)| {
                TransactionInput::new(
                    *hash,
                    *index,
                    &sender.public_key,
                    &sender.private_key,
                    &outputs,
                )
            })
            .collect();

        Self::new(inputs, outputs)
    }

    pub fn coinbase(block_index: u32, outputs: Vec<TransactionOutput>) -> Self {
        let inputs = vec![];

        Transaction {
            hash: Self::create_hash(&inputs, &outputs, Some(block_index)),
            inputs,
            outputs,
            coinbase_block_index: Some(block_index),
        }
    }
}

#[cfg(test)]
mod tests;
