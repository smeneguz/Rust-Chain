pub trait CryptoBackend {
    type PublicKey: CryptoKey;
    type PrivateKey: CryptoKey;
    type Signature: CryptoSignature;
    type KeyPair;

    fn get_name() -> String;
    fn generate_keypair() -> Self::KeyPair;
    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature;
    fn verify(message: &[u8], signature: &Self::Signature, public_key: &Self::PublicKey) -> bool;
}

pub trait CryptoKey {
    type Bytes;

    fn to_bytes(&self) -> Self::Bytes;
    fn from_bytes(bytes: &Self::Bytes) -> Self;
}

pub trait CryptoSignature: Sized {
    type Bytes;

    fn to_bytes(&self) -> Self::Bytes;
    fn from_bytes(bytes: &Self::Bytes) -> Option<Self>;
}
