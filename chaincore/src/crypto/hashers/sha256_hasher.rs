use core::fmt;

use sha2::{Digest, Sha256};

use crate::crypto::crypto_hasher::{CryptoHash, CryptoHasher};

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub struct Sha256Hash([u8; 32]);

impl CryptoHash for Sha256Hash {
    type Output = [u8; 32];

    fn zero() -> Self {
        Self([0u8; 32])
    }

    fn as_bytes(&self) -> &[u8] {
        &self.0[..]
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 32 {
            return None;
        }

        Some(Self(bytes.try_into().ok().unwrap()))
    }

    fn to_bytes(&self) -> Self::Output {
        self.0
    }
}

impl fmt::Debug for Sha256Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.as_bytes()))
    }
}

pub struct Sha256Hasher {
    hasher: Sha256,
}

impl Sha256Hasher {
    pub fn new() -> Self {
        Sha256Hasher {
            hasher: Sha256::new(),
        }
    }
}

impl CryptoHasher for Sha256Hasher {
    type Hasher = Sha256;
    type Hash = Sha256Hash;

    fn init(&mut self) {
        self.hasher = Sha256::new();
    }

    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn finalize(self) -> Self::Hash {
        Sha256Hash(self.hasher.finalize().into())
    }
}
