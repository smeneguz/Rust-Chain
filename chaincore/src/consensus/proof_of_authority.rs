use crate::crypto::{crypto_backend::CryptoKey, PublicKey};

pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
}

impl ProofOfAuthority {
    pub fn new() -> Self {
        ProofOfAuthority {
            authorized_signers: Vec::new(),
        }
    }

    fn find_signer(&self, signer: &PublicKey) -> Result<usize, usize> {
        self.authorized_signers
            .binary_search_by_key(&signer.to_bytes(), |s| s.to_bytes())
    }

    pub fn add_signer(&mut self, signer: &PublicKey) -> bool {
        match self.find_signer(signer) {
            Ok(_) => false,
            Err(position) => {
                self.authorized_signers.insert(position, signer.clone());
                true
            }
        }
    }

    pub fn remove_signer(&mut self, signer: PublicKey) -> bool {
        match self.find_signer(&signer) {
            Ok(position) => {
                self.authorized_signers.remove(position);
                true
            }
            Err(_) => false,
        }
    }

    pub fn is_signer_valid(&self, signer: &PublicKey) -> bool {
        self.find_signer(signer).is_ok()
    }

    pub fn signers(&self) -> &[PublicKey] {
        &self.authorized_signers
    }
}

#[cfg(test)]
mod tests;
