use crate::crypto::{
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    Hash,
};

use super::merkle_root;

fn leaf(value: u8) -> Hash {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(&[value]);

    hasher.finalize()
}

#[test]
fn an_empty_list_has_the_zero_root() {
    assert_eq!(merkle_root(&[]), Hash::zero());
}

#[test]
fn the_root_depends_on_every_leaf() {
    let original = merkle_root(&[leaf(1), leaf(2), leaf(3), leaf(4)]);

    assert_ne!(original, merkle_root(&[leaf(1), leaf(2), leaf(3), leaf(5)]));
}

#[test]
fn the_root_depends_on_the_order_of_the_leaves() {
    assert_ne!(
        merkle_root(&[leaf(1), leaf(2)]),
        merkle_root(&[leaf(2), leaf(1)])
    );
}

#[test]
fn a_repeated_last_leaf_changes_the_root() {
    assert_ne!(
        merkle_root(&[leaf(1), leaf(2), leaf(3)]),
        merkle_root(&[leaf(1), leaf(2), leaf(3), leaf(3)])
    );
}

#[test]
fn an_inner_node_cannot_be_presented_as_a_leaf() {
    let root = merkle_root(&[leaf(1), leaf(2)]);

    assert_ne!(root, merkle_root(&[root]));
}
