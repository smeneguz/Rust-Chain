use chaincore::crypto::{
    backends::ActiveCryptoBackend,
    crypto_backend::{CryptoBackend, CryptoKey},
};
use clap::Parser;

#[derive(Parser, Debug)]
#[command()]
pub struct Args {}

pub fn exec(_args: &Args) {
    let key_pair = ActiveCryptoBackend::generate_keypair();

    println!(
        "Current crypto backend: {}",
        ActiveCryptoBackend::get_name()
    );

    println!(
        "Public Key: {:?}",
        hex::encode(key_pair.public_key.to_bytes())
    );
    println!(
        "Private Key: {:?}",
        hex::encode(key_pair.private_key.to_bytes())
    );
}
