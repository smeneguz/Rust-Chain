pub mod sha3_hasher;

#[cfg(feature = "sha3")]
pub use sha3_hasher::Sha3Hasher as ActiveCryptoHasher;
