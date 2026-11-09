use crate::crypto::{
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    Hash,
};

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

#[cfg(test)]
mod tests;
