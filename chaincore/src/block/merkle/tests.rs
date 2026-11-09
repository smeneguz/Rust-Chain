use crate::crypto::{
    crypto_hasher::{CryptoHash, CryptoHasher},
    hashers::ActiveCryptoHasher,
    Hash,
};

use super::{merkle_proof, merkle_root, verify_merkle_proof};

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

#[test]
fn every_leaf_has_a_valid_proof_for_any_list_size() {
    for size in 1..=33u8 {
        let leaves: Vec<Hash> = (0..size).map(leaf).collect();
        let root = merkle_root(&leaves);

        for (index, value) in leaves.iter().enumerate() {
            let proof = merkle_proof(&leaves, index).unwrap();

            assert!(verify_merkle_proof(&root, value, &proof));
        }
    }
}

#[test]
fn a_proof_does_not_verify_another_leaf() {
    let leaves: Vec<Hash> = (0..8).map(leaf).collect();
    let root = merkle_root(&leaves);
    let proof = merkle_proof(&leaves, 3).unwrap();

    assert!(!verify_merkle_proof(&root, &leaf(200), &proof));
}

#[test]
fn a_proof_grows_with_the_logarithm_of_the_list() {
    let leaves: Vec<Hash> = (0..=255).map(leaf).collect();

    assert_eq!(merkle_proof(&leaves, 7).unwrap().steps.len(), 8);
}

#[test]
fn there_is_no_proof_outside_the_list() {
    assert!(merkle_proof(&[leaf(1)], 1).is_none());
}
