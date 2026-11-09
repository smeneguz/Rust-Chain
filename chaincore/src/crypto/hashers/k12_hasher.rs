use core::fmt;

use k12::{
    digest::{ExtendableOutput, Update},
    KangarooTwelve,
};

use crate::crypto::crypto_hasher::{CryptoHash, CryptoHasher};

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub struct K12Hash([u8; 32]);

impl CryptoHash for K12Hash {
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

impl fmt::Debug for K12Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", hex::encode(self.as_bytes()))
    }
}

pub struct K12Hasher {
    hasher: KangarooTwelve<'static>,
}

impl K12Hasher {
    pub fn new() -> Self {
        K12Hasher {
            hasher: KangarooTwelve::default(),
        }
    }
}

impl CryptoHasher for K12Hasher {
    type Hasher = KangarooTwelve<'static>;
    type Hash = K12Hash;

    fn init(&mut self) {
        self.hasher = KangarooTwelve::default()
    }

    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn finalize(self) -> Self::Hash {
        let bytes: [u8; 32] = self
            .hasher
            .finalize_boxed(32)
            .as_ref()
            .try_into()
            .expect("Invalid hash length");

        K12Hash(bytes)
    }
}
