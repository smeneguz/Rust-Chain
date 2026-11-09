use crate::crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend};

use super::ProofOfAuthority;

#[test]
fn signer_order_does_not_depend_on_insertion_order() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let c = ActiveCryptoBackend::generate_keypair();

    let mut first = ProofOfAuthority::new();
    first.add_signer(&a.public_key);
    first.add_signer(&b.public_key);
    first.add_signer(&c.public_key);

    let mut second = ProofOfAuthority::new();
    second.add_signer(&c.public_key);
    second.add_signer(&a.public_key);
    second.add_signer(&b.public_key);

    assert_eq!(first.signers(), second.signers());
}

#[test]
fn does_not_add_the_same_signer_twice() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new();

    assert!(poa.add_signer(&key_pair.public_key));
    assert!(!poa.add_signer(&key_pair.public_key));
    assert_eq!(poa.signers().len(), 1);
}

#[test]
fn removes_a_signer() {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new();
    poa.add_signer(&key_pair.public_key);

    assert!(poa.remove_signer(key_pair.public_key.clone()));
    assert!(!poa.is_signer_valid(&key_pair.public_key));
    assert!(!poa.remove_signer(key_pair.public_key.clone()));
}

#[test]
fn has_no_expected_signer_without_validators() {
    let poa = ProofOfAuthority::new();

    assert_eq!(poa.expected_signer(1), None);
}

#[test]
fn rotates_expected_signer_with_block_index() {
    let a = ActiveCryptoBackend::generate_keypair();
    let b = ActiveCryptoBackend::generate_keypair();
    let c = ActiveCryptoBackend::generate_keypair();

    let mut poa = ProofOfAuthority::new();
    poa.add_signer(&a.public_key);
    poa.add_signer(&b.public_key);
    poa.add_signer(&c.public_key);

    let signers = poa.signers().to_vec();

    for index in 0..9u32 {
        assert_eq!(
            poa.expected_signer(index),
            Some(&signers[index as usize % 3])
        );
    }
}
