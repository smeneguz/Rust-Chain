use serde::{Deserialize, Serialize};

use crate::crypto::{serialization::hex_public_key, PublicKey};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransactionOutput {
    #[serde(with = "hex_public_key")]
    pub recipient: PublicKey,
    pub amount: u64,
}
