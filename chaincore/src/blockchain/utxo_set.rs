use std::collections::HashMap;

use log::debug;

use crate::{
    block::Block,
    crypto::PublicKey,
    errors::TxValidationError,
    transaction::{transaction_input::TransactionInput, transaction_output::TransactionOutput},
};

use super::{utxo::Utxo, utxo_ref::UtxoRef};

pub struct UtxoSet {
    pub utxos: HashMap<UtxoRef, Utxo>,
}

impl UtxoSet {
    pub fn new() -> Self {
        UtxoSet {
            utxos: HashMap::new(),
        }
    }

    pub fn update_utxos_for_block(&mut self, block: &Block) {
        for tx in &block.transactions {
            for input in &tx.inputs {
                let utxo_ref = UtxoRef::from_input(input);

                self.mark_as_spent(&utxo_ref, block.index);
            }

            for (index, output) in tx.outputs.iter().enumerate() {
                self.add_utxo(
                    UtxoRef {
                        transaction_hash: tx.hash,
                        output_index: index as u32,
                    },
                    output,
                );
            }
        }
    }

    pub fn revert_block(&mut self, block: &Block) {
        for tx in block.transactions.iter().rev() {
            for output_index in 0..tx.outputs.len() as u32 {
                self.utxos.remove(&UtxoRef {
                    transaction_hash: tx.hash,
                    output_index,
                });
            }

            for input in &tx.inputs {
                if let Some(utxo) = self.utxos.get_mut(&UtxoRef::from_input(input)) {
                    utxo.spent_in_block = None;
                }
            }
        }
    }

    pub fn add_utxo(&mut self, utxo_ref: UtxoRef, output: &TransactionOutput) {
        if self.utxos.contains_key(&utxo_ref) {
            debug!("Duplicate UTXO found, skipping: {:?}", utxo_ref);
            return;
        }

        self.utxos.insert(utxo_ref, Utxo::new(output));
    }

    pub fn unspent_for(&self, owner: &PublicKey) -> Vec<(&UtxoRef, &Utxo)> {
        self.utxos
            .iter()
            .filter(|(_, utxo)| !utxo.is_spent() && utxo.output.recipient == *owner)
            .collect()
    }

    pub fn get_utxo_for_input(&self, input: &TransactionInput) -> Result<&Utxo, TxValidationError> {
        let key = UtxoRef::from_input(input);

        match self.utxos.get(&key) {
            Some(utxo) => Ok(utxo),
            None => Err(TxValidationError::MissingUtxo(key)),
        }
    }

    pub fn is_input_valid(&self, input: &TransactionInput) -> bool {
        self.get_utxo_for_input(input).is_ok()
    }

    pub fn is_input_spent(&self, input: &TransactionInput) -> bool {
        self.get_utxo_for_input(input)
            .map(|u| u.is_spent())
            .unwrap_or(true)
    }

    pub fn mark_as_spent(&mut self, utxo_ref: &UtxoRef, block_index: u32) -> bool {
        let utxo = match self.utxos.get_mut(&utxo_ref) {
            Some(utxo) => utxo,
            None => return false,
        };

        utxo.spent_in_block = Some(block_index);

        true
    }
}
