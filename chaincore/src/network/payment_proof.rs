use serde::{Deserialize, Serialize};

use crate::{
    block::{
        block_header::BlockHeader,
        merkle::{merkle_proof, verify_merkle_proof, MerkleProof},
    },
    blockchain::Blockchain,
    crypto::{serialization::hex_hash, Hash},
};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentProofRequest {
    #[serde(with = "hex_hash")]
    pub transaction_hash: Hash,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Inclusion {
    pub block_index: u32,
    pub proof: MerkleProof,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaymentProofResponse {
    pub headers: Vec<BlockHeader>,
    pub inclusion: Option<Inclusion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentStatus {
    Confirmed { confirmations: u32 },
    NotFound,
    InvalidProof,
    NoPeers,
}

pub fn create_payment_proof(
    blockchain: &Blockchain,
    transaction_hash: &Hash,
) -> PaymentProofResponse {
    let inclusion = blockchain
        .get_blocks_from(0, usize::MAX)
        .iter()
        .find_map(|block| {
            let hashes: Vec<Hash> = block.transactions.iter().map(|tx| tx.hash).collect();
            let position = hashes.iter().position(|hash| hash == transaction_hash)?;

            Some(Inclusion {
                block_index: block.index,
                proof: merkle_proof(&hashes, position)?,
            })
        });

    PaymentProofResponse {
        headers: blockchain.get_headers(),
        inclusion,
    }
}

fn is_linked_chain(genesis_hash: &Hash, headers: &[BlockHeader]) -> bool {
    let Some(genesis) = headers.first() else {
        return false;
    };

    genesis.hash == *genesis_hash
        && genesis.is_valid()
        && headers.windows(2).all(|pair| {
            pair[1].previous_block_hash == pair[0].hash
                && pair[1].index == pair[0].index + 1
                && pair[1].is_valid()
        })
}

pub fn verify_payment(
    genesis_hash: &Hash,
    transaction_hash: &Hash,
    response: &PaymentProofResponse,
) -> PaymentStatus {
    if !is_linked_chain(genesis_hash, &response.headers) {
        return PaymentStatus::InvalidProof;
    }

    let Some(inclusion) = &response.inclusion else {
        return PaymentStatus::NotFound;
    };

    let Some(header) = response.headers.get(inclusion.block_index as usize) else {
        return PaymentStatus::InvalidProof;
    };

    if !verify_merkle_proof(
        &header.transactions_root,
        transaction_hash,
        &inclusion.proof,
    ) {
        return PaymentStatus::InvalidProof;
    }

    PaymentStatus::Confirmed {
        confirmations: response.headers.len() as u32 - 1 - inclusion.block_index,
    }
}

#[cfg(test)]
mod tests;
