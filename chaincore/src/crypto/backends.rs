pub mod ed25519_backend;

#[cfg(feature = "ed25519")]
pub use ed25519_backend::Ed25519Backend as ActiveCryptoBackend;
