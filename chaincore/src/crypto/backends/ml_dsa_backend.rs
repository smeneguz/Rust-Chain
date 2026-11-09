use ml_dsa::{
    signature::{Signer, Verifier},
    KeyGen, MlDsa65, Signature as _S, SigningKey, VerifyingKey,
};
use rand::rngs::OsRng;

use crate::crypto::crypto_backend::{CryptoBackend, CryptoKey, CryptoSignature};

pub struct MlDsaBackend;

#[derive(Debug, Clone)]
pub struct PublicKey(Box<VerifyingKey<MlDsa65>>);

impl CryptoKey for PublicKey {
    type Bytes = [u8; 1952];

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        let verifying_key = VerifyingKey::<MlDsa65>::decode(bytes.into());

        Self(Box::new(verifying_key))
    }

    fn to_bytes(&self) -> Self::Bytes {
        self.0.encode().try_into().expect("Wrong public key length")
    }
}

impl std::hash::Hash for PublicKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.encode().hash(state);
    }
}

impl core::cmp::PartialEq for PublicKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.encode() == other.0.encode()
    }
}

impl core::cmp::Eq for PublicKey {}

#[derive(Clone, Debug)]
pub struct Signature(_S<MlDsa65>);

impl CryptoSignature for Signature {
    type Bytes = Vec<u8>;

    fn to_bytes(&self) -> Self::Bytes {
        self.0.encode().to_vec()
    }

    fn from_bytes(bytes: &Self::Bytes) -> Option<Self> {
        _S::<MlDsa65>::decode(bytes.as_slice().try_into().ok()?).map(Signature)
    }
}

impl std::hash::Hash for Signature {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.encode().hash(state);
    }
}

impl core::cmp::PartialEq for Signature {
    fn eq(&self, other: &Self) -> bool {
        self.0.encode() == other.0.encode()
    }
}

impl core::cmp::Eq for Signature {}

#[derive(Debug, Clone)]
pub struct PrivateKey(Box<SigningKey<MlDsa65>>);

impl CryptoKey for PrivateKey {
    type Bytes = [u8; 4032];

    fn from_bytes(bytes: &Self::Bytes) -> Self {
        let private_key = SigningKey::<MlDsa65>::decode(bytes.into());

        Self(Box::new(private_key))
    }

    fn to_bytes(&self) -> Self::Bytes {
        self.0
            .encode()
            .try_into()
            .expect("Wrong private key length")
    }
}

impl std::hash::Hash for PrivateKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.encode().hash(state);
    }
}

impl core::cmp::PartialEq for PrivateKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.encode() == other.0.encode()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyPair {
    pub private_key: PrivateKey,
    pub public_key: PublicKey,
}

impl CryptoBackend for MlDsaBackend {
    type PublicKey = PublicKey;
    type PrivateKey = PrivateKey;
    type Signature = Signature;
    type KeyPair = KeyPair;

    fn get_name() -> String {
        String::from("Ml Dsa 65")
    }

    fn generate_keypair() -> Self::KeyPair {
        let mut csprng = OsRng::default();
        let key_pair = MlDsa65::key_gen(&mut csprng);

        KeyPair {
            private_key: PrivateKey(Box::new(key_pair.signing_key().clone())),
            public_key: PublicKey(Box::new(key_pair.verifying_key().clone())),
        }
    }

    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature {
        let signature = private_key.0.sign(message);

        Signature(signature)
    }

    fn verify(message: &[u8], signature: &Self::Signature, public_key: &Self::PublicKey) -> bool {
        public_key.0.verify(message, &signature.0).is_ok()
    }
}
