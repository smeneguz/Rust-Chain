use crate::{block::Block, blockchain::utxo_ref::UtxoRef};

#[derive(Debug)]
pub enum TxValidationError {
    MissingUtxo(UtxoRef),
    AmountOverflow,
}

#[derive(Debug)]
pub enum BlockValidationError<'a> {
    InvalidBlock(&'a Block),
    InvalidBlockIndex(u32),
}
