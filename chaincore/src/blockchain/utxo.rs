use crate::transaction::transaction_output::TransactionOutput;

pub struct Utxo {
    pub output: TransactionOutput,
    pub spent_in_block: Option<u32>,
}

impl Utxo {
    pub fn new(output: &TransactionOutput) -> Self {
        Utxo {
            output: output.clone(),
            spent_in_block: None,
        }
    }

    pub fn is_spent(&self) -> bool {
        return self.spent_in_block.is_some();
    }

    pub fn mark_as_spent(&mut self, block_number: u32) {
        self.spent_in_block = Some(block_number);
    }
}
