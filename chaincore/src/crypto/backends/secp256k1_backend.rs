use k256::{
    ecdsa::{
        signature::{Signer, Verifier},
        Signature as _S, SigningKey, VerifyingKey,
    },
    EncodedPoint,
};
use rand::rngs::OsRng;

use crate::crypto::crypto_backend::{CryptoBackend, CryptoKey, CryptoSignature};

pub struct Secp256k1Backend;

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct PublicKey(VerifyingKey);

impl std::hash::Hash for PublicKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_sec1_bytes().hash(state);
    }
}

impl CryptoKey for PublicKey {
    type Bytes = [u8; 33];

    fn to_bytes(&self) -> Self::Bytes {
        self.0
            .to_encoded_point(true)
            .as_bytes()
            .try_into()
            .expect("Wrong public key length")
    }

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        let verifying_key =
            VerifyingKey::from_encoded_point(&EncodedPoint::from_bytes(bytes).unwrap()).unwrap();

        PublicKey(verifying_key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateKey(pub SigningKey);

impl std::hash::Hash for PrivateKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bytes().hash(state);
    }
}

impl CryptoKey for PrivateKey {
    type Bytes = [u8; 32];

    fn to_bytes(&self) -> Self::Bytes {
        self.0.to_bytes().into()
    }

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        let Ok(signing_key) = SigningKey::from_bytes(bytes.into()) else {
            panic!("Invalid private key provided");
        };

        PrivateKey(signing_key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature(pub _S);

impl std::hash::Hash for Signature {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bytes().hash(state);
    }
}

impl CryptoSignature for Signature {
    type Bytes = [u8; 64];

    fn to_bytes(&self) -> Self::Bytes {
        self.0.to_bytes().into()
    }

    fn from_bytes(bytes: &Self::Bytes) -> Option<Self> {
        _S::from_slice(bytes).ok().map(Signature)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPair {
    pub private_key: PrivateKey,
    pub public_key: PublicKey,
}

impl CryptoBackend for Secp256k1Backend {
    type PublicKey = PublicKey;
    type PrivateKey = PrivateKey;
    type Signature = Signature;
    type KeyPair = KeyPair;

    fn get_name() -> String {
        String::from("Secp256k1")
    }

    fn generate_keypair() -> Self::KeyPair {
        let signing_key = SigningKey::random(&mut OsRng::default());
        let public_key = PublicKey(VerifyingKey::from(&signing_key));

        KeyPair {
            private_key: PrivateKey(signing_key),
            public_key,
        }
    }

    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature {
        let signature: Self::Signature = Signature(private_key.0.sign(message));

        signature
    }

    fn verify(message: &[u8], signature: &Self::Signature, public_key: &Self::PublicKey) -> bool {
        public_key.0.verify(message, &signature.0).is_ok()
    }
}
