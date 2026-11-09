pub mod ed25519_backend;
pub mod ml_dsa_backend;
pub mod secp256k1_backend;

#[cfg(feature = "ed25519")]
pub use ed25519_backend::Ed25519Backend as ActiveCryptoBackend;

#[cfg(feature = "secp256k1")]
pub use secp256k1_backend::Secp256k1Backend as ActiveCryptoBackend;

#[cfg(feature = "ml-dsa")]
pub use ml_dsa_backend::MlDsaBackend as ActiveCryptoBackend;
