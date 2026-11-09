use core::fmt;

use sha3::{Digest, Sha3_256};

use crate::crypto::crypto_hasher::{CryptoHash, CryptoHasher};

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub struct Sha3Hash([u8; 32]);

impl CryptoHash for Sha3Hash {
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

impl fmt::Debug for Sha3Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.as_bytes()))
    }
}

pub struct Sha3Hasher {
    hasher: Sha3_256,
}

impl Sha3Hasher {
    pub fn new() -> Self {
        Sha3Hasher {
            hasher: Sha3_256::new(),
        }
    }
}

impl CryptoHasher for Sha3Hasher {
    type Hasher = Sha3_256;
    type Hash = Sha3Hash;

    fn init(&mut self) {
        self.hasher = Sha3_256::new();
    }

    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn finalize(self) -> Self::Hash {
        Sha3Hash(self.hasher.finalize().into())
    }
}
