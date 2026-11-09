use std::{error::Error, fs::read_to_string};

use chaincore::{
    block::Block,
    transaction::{transaction_output::TransactionOutput, Transaction},
};
use serde::Deserialize;

use super::config::{parse_public_key, NodeIdentity};

#[derive(Deserialize)]
#[serde(tag = "engine", content = "config", rename_all = "lowercase")]
pub enum ConsensusSettings {
    Dummy {
        wait: u64,
    },
    Poa {
        block_time: u64,
        validators: Vec<String>,
    },
    Pow {
        difficulty: u32,
        reward: u64,
        block_time: u64,
        adjustment_interval: u32,
    },
}

#[derive(Deserialize)]
pub struct GenesisAllocation {
    pub address: String,
    pub amount: u64,
}

#[derive(Deserialize)]
pub struct Genesis {
    pub consensus: ConsensusSettings,
    pub timestamp: u128,
    pub genesis_identity: NodeIdentity,
    pub coinbase: Vec<GenesisAllocation>,
}

impl Genesis {
    pub fn from_file(filename: &str) -> Result<Genesis, Box<dyn Error>> {
        let content = read_to_string(filename)?;

        Ok(serde_json::from_str(&content)?)
    }

    pub fn block(&self) -> Result<Block, Box<dyn Error>> {
        let mut outputs = Vec::new();

        for allocation in &self.coinbase {
            outputs.push(TransactionOutput {
                recipient: parse_public_key(&allocation.address)?,
                amount: allocation.amount,
            });
        }

        let key_pair = self.genesis_identity.key_pair()?;

        Ok(Block::genesis(
            vec![Transaction::new(vec![], outputs)],
            self.timestamp,
            &key_pair.public_key,
            &key_pair.private_key,
        ))
    }
}

#[cfg(test)]
mod tests;
