use crate::{
    block::{block_metadata::BlockMetadata, Block},
    blockchain::Blockchain,
    crypto::{
        backends::ActiveCryptoBackend, crypto_backend::CryptoBackend, crypto_hasher::CryptoHash,
        Hash, KeyPair,
    },
    transaction::{transaction_output::TransactionOutput, Transaction},
};

use super::{create_payment_proof, verify_payment, PaymentStatus};

fn create_chain(owner: &KeyPair) -> (Blockchain, Transaction) {
    let genesis = Block::genesis(
        vec![Transaction::new(
            vec![],
            vec![TransactionOutput {
                amount: 100,
                recipient: owner.public_key.clone(),
            }],
        )],
        0,
        &owner.public_key,
        &owner.private_key,
    );
    let mut chain = Blockchain::from_genesis("test", genesis);
    let transfer = chain
        .create_transfer(owner, &owner.public_key, 90, 10)
        .unwrap();
    let block = Block::new(
        1,
        chain.get_current_block().hash,
        vec![transfer.clone()],
        BlockMetadata::None,
        &owner.public_key,
        &owner.private_key,
    );
    assert!(chain.add_block(block));

    let next = Block::new(
        2,
        chain.get_current_block().hash,
        vec![],
        BlockMetadata::None,
        &owner.public_key,
        &owner.private_key,
    );
    assert!(chain.add_block(next));

    (chain, transfer)
}

fn genesis_hash(chain: &Blockchain) -> Hash {
    chain.get_block_with_index(0).unwrap().hash
}

#[test]
fn confirms_a_transaction_from_headers_and_a_proof() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, transfer) = create_chain(&owner);

    let response = create_payment_proof(&chain, &transfer.hash);

    assert_eq!(
        verify_payment(&genesis_hash(&chain), &transfer.hash, &response),
        PaymentStatus::Confirmed { confirmations: 1 }
    );
}

#[test]
fn reports_an_unknown_transaction() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, _) = create_chain(&owner);

    let response = create_payment_proof(&chain, &Hash::zero());

    assert_eq!(
        verify_payment(&genesis_hash(&chain), &Hash::zero(), &response),
        PaymentStatus::NotFound
    );
}

#[test]
fn rejects_a_proof_for_another_transaction() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, transfer) = create_chain(&owner);

    let response = create_payment_proof(&chain, &transfer.hash);

    assert_eq!(
        verify_payment(&genesis_hash(&chain), &Hash::zero(), &response),
        PaymentStatus::InvalidProof
    );
}

#[test]
fn rejects_headers_from_another_chain() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, transfer) = create_chain(&owner);

    let response = create_payment_proof(&chain, &transfer.hash);

    assert_eq!(
        verify_payment(&Hash::zero(), &transfer.hash, &response),
        PaymentStatus::InvalidProof
    );
}

#[test]
fn rejects_a_chain_with_a_header_removed() {
    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, transfer) = create_chain(&owner);

    let mut response = create_payment_proof(&chain, &transfer.hash);
    response.headers.remove(1);

    assert_eq!(
        verify_payment(&genesis_hash(&chain), &transfer.hash, &response),
        PaymentStatus::InvalidProof
    );
}

#[test]
fn rejects_an_altered_genesis_header() {
    use crate::{
        block::merkle::{merkle_proof, merkle_root},
        network::payment_proof::Inclusion,
    };

    let owner = ActiveCryptoBackend::generate_keypair();
    let (chain, _) = create_chain(&owner);
    let forged = Hash::zero();
    let leaves = [forged];

    let mut response = create_payment_proof(&chain, &forged);
    response.headers[0].transactions_root = merkle_root(&leaves);
    response.inclusion = Some(Inclusion {
        block_index: 0,
        proof: merkle_proof(&leaves, 0).unwrap(),
    });

    assert_eq!(
        verify_payment(&genesis_hash(&chain), &forged, &response),
        PaymentStatus::InvalidProof
    );
}
