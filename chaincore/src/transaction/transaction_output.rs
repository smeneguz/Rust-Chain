use crate::crypto::PublicKey;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionOutput {
    pub recipient: PublicKey,
    pub amount: u64,
}
