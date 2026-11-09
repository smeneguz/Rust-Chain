use serde::{Deserialize, Serialize};

use crate::crypto::{
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    serialization::hex_hash,
    Hash,
};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ProofStep {
    #[serde(with = "hex_hash")]
    pub sibling: Hash,
    pub sibling_is_left: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct MerkleProof {
    pub steps: Vec<ProofStep>,
}

const LEAF_PREFIX: u8 = 0;
const NODE_PREFIX: u8 = 1;

fn hash_leaf(leaf: &Hash) -> Hash {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(&[LEAF_PREFIX]);
    hasher.update(leaf.as_bytes());

    hasher.finalize()
}

fn hash_node(left: &Hash, right: &Hash) -> Hash {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(&[NODE_PREFIX]);
    hasher.update(left.as_bytes());
    hasher.update(right.as_bytes());

    hasher.finalize()
}

fn next_level(level: &[Hash]) -> Vec<Hash> {
    level
        .chunks(2)
        .map(|pair| match pair {
            [left, right] => hash_node(left, right),
            _ => pair[0],
        })
        .collect()
}

pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return Hash::zero();
    }

    let mut level: Vec<Hash> = leaves.iter().map(hash_leaf).collect();

    while level.len() > 1 {
        level = next_level(&level);
    }

    level[0]
}

pub fn merkle_proof(leaves: &[Hash], index: usize) -> Option<MerkleProof> {
    if index >= leaves.len() {
        return None;
    }

    let mut level: Vec<Hash> = leaves.iter().map(hash_leaf).collect();
    let mut position = index;
    let mut steps = Vec::new();

    while level.len() > 1 {
        let sibling_position = position ^ 1;

        if let Some(sibling) = level.get(sibling_position) {
            steps.push(ProofStep {
                sibling: *sibling,
                sibling_is_left: sibling_position < position,
            });
        }

        level = next_level(&level);
        position /= 2;
    }

    Some(MerkleProof { steps })
}

pub fn verify_merkle_proof(root: &Hash, leaf: &Hash, proof: &MerkleProof) -> bool {
    let computed = proof.steps.iter().fold(hash_leaf(leaf), |current, step| {
        if step.sibling_is_left {
            hash_node(&step.sibling, &current)
        } else {
            hash_node(&current, &step.sibling)
        }
    });

    computed == *root
}

#[cfg(test)]
mod tests;
