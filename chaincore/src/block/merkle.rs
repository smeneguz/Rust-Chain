use crate::crypto::{
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    Hash,
};

fn hash_pair(left: &Hash, right: &Hash) -> Hash {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(left.as_bytes());
    hasher.update(right.as_bytes());

    hasher.finalize()
}

pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return Hash::zero();
    }

    let mut level = leaves.to_vec();

    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| hash_pair(&pair[0], pair.last().unwrap()))
            .collect();
    }

    level[0]
}

#[cfg(test)]
mod tests;
