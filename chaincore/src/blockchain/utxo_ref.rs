use crate::{crypto::Hash, transaction::transaction_input::TransactionInput};

#[derive(PartialEq, Eq, Hash, Debug)]
pub struct UtxoRef {
    pub transaction_hash: Hash,
    pub output_index: u32,
}

impl UtxoRef {
    pub fn from_input(input: &TransactionInput) -> Self {
        UtxoRef {
            transaction_hash: input.previous_tx_hash,
            output_index: input.output_index,
        }
    }
}
