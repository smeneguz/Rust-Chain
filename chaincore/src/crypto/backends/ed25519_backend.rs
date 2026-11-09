use core::fmt;

use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;

use crate::crypto::crypto_backend::{CryptoBackend, CryptoKey, CryptoSignature};

pub struct Ed25519Backend;

#[derive(Clone, PartialEq, Eq, Copy, Hash)]
pub struct PublicKey([u8; 32]);

impl CryptoKey for PublicKey {
    type Bytes = [u8; 32];

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        PublicKey(bytes.clone())
    }

    fn to_bytes(&self) -> Self::Bytes {
        self.0
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.0))
    }
}

#[derive(Clone, PartialEq, Eq, Copy, Hash)]
pub struct PrivateKey([u8; 32]);

impl CryptoKey for PrivateKey {
    type Bytes = [u8; 32];

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        PrivateKey(bytes.clone())
    }

    fn to_bytes(&self) -> Self::Bytes {
        self.0
    }
}

impl fmt::Debug for PrivateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.0))
    }
}

#[derive(Clone, PartialEq, Eq, Copy, Hash)]
pub struct Signature([u8; 64]);

impl CryptoSignature for Signature {
    type Bytes = [u8; 64];

    fn to_bytes(&self) -> Self::Bytes {
        self.0
    }

    fn from_bytes(bytes: &Self::Bytes) -> Option<Self> {
        Some(Signature(*bytes))
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPair {
    pub private_key: PrivateKey,
    pub public_key: PublicKey,
}

impl CryptoBackend for Ed25519Backend {
    type PublicKey = PublicKey;
    type PrivateKey = PrivateKey;
    type Signature = Signature;
    type KeyPair = KeyPair;

    fn get_name() -> String {
        String::from("Ed25519")
    }

    fn generate_keypair() -> Self::KeyPair {
        let mut csprng = OsRng::default();
        let signing_key: SigningKey = SigningKey::generate(&mut csprng);
        let verifying_key: VerifyingKey = signing_key.verifying_key();

        Self::KeyPair {
            private_key: PrivateKey(signing_key.to_bytes()),
            public_key: PublicKey(verifying_key.to_bytes()),
        }
    }

    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature {
        let signing_key = SigningKey::from(private_key.0);
        let signature = signing_key.sign(message);

        Signature(signature.to_bytes())
    }

    fn verify(message: &[u8], signature: &Self::Signature, public_key: &Self::PublicKey) -> bool {
        match VerifyingKey::from_bytes(&public_key.to_bytes()) {
            Ok(public_key) => {
                let _sig = ed25519_dalek::Signature::from_bytes(&signature.0);

                public_key.verify(message, &_sig).is_ok()
            }
            Err(_) => false,
        }
    }
}
