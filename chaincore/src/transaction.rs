pub mod transaction_input;
pub mod transaction_output;

use std::collections::HashSet;

use transaction_input::TransactionInput;
use transaction_output::TransactionOutput;

use crate::{
    blockchain::utxo_ref::UtxoRef,
    crypto::{
        crypto_backend::{CryptoKey, CryptoSignature},
        crypto_hasher::{CryptoHash, CryptoHasher},
        hashers::ActiveCryptoHasher,
        Hash,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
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
        return self.has_no_duplicate_inputs();
    }

    pub fn get_output_total(&self) -> u64 {
        let mut total: u64 = 0;
        for output in &self.outputs {
            total += output.amount;
        }

        total
    }

    fn create_hash(inputs: &Vec<TransactionInput>, outputs: &Vec<TransactionOutput>) -> Hash {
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

        hasher.finalize().into()
    }

    pub fn print_hash(&self) -> String {
        hex::encode(self.hash.as_bytes())
    }

    pub fn new(inputs: Vec<TransactionInput>, outputs: Vec<TransactionOutput>) -> Self {
        Transaction {
            hash: Self::create_hash(&inputs, &outputs),
            inputs: inputs,
            outputs: outputs,
        }
    }
}

#[cfg(test)]
mod tests;
