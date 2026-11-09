use crate::crypto::{backends::ActiveCryptoBackend, hashers::ActiveCryptoHasher};

pub mod backends;
pub mod crypto_backend;
pub mod crypto_hasher;
pub mod hashers;
pub mod serialization;

pub type Signature = <ActiveCryptoBackend as crypto_backend::CryptoBackend>::Signature;
pub type PublicKey = <ActiveCryptoBackend as crypto_backend::CryptoBackend>::PublicKey;
pub type PrivateKey = <ActiveCryptoBackend as crypto_backend::CryptoBackend>::PrivateKey;
pub type KeyPair = <ActiveCryptoBackend as crypto_backend::CryptoBackend>::KeyPair;
pub type Hash = <ActiveCryptoHasher as crypto_hasher::CryptoHasher>::Hash;
