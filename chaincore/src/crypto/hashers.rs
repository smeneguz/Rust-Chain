pub mod k12_hasher;
pub mod sha256_hasher;
pub mod sha3_hasher;

#[cfg(feature = "sha256")]
pub use sha256_hasher::Sha256Hasher as ActiveCryptoHasher;

#[cfg(feature = "sha3")]
pub use sha3_hasher::Sha3Hasher as ActiveCryptoHasher;

#[cfg(feature = "k12")]
pub use k12_hasher::K12Hasher as ActiveCryptoHasher;
