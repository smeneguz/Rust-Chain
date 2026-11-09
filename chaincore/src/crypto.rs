use crate::crypto::hashers::ActiveCryptoHasher;

pub mod crypto_hasher;
pub mod hashers;

pub type Hash = <ActiveCryptoHasher as crypto_hasher::CryptoHasher>::Hash;
