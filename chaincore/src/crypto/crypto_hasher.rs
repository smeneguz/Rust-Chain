pub trait CryptoHash: Sized {
    type Output: AsRef<[u8]> + Into<Vec<u8>>;

    fn zero() -> Self;
    fn as_bytes(&self) -> &[u8];
    fn from_bytes(bytes: &[u8]) -> Option<Self>;
    fn to_bytes(&self) -> Self::Output;
    fn to_vec(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
}

pub trait CryptoHasher {
    type Hasher;
    type Hash: CryptoHash;

    fn init(&mut self);
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Hash;
}
