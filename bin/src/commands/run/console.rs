use std::{error::Error, sync::Mutex};

use chaincore::{
    blockchain::Blockchain,
    crypto::{KeyPair, PublicKey},
};

use crate::config::config::parse_public_key;

const USAGE: &str = "Available commands: balance [public key]";

pub fn execute(line: &str, blockchain: &Mutex<Blockchain>, identity: &KeyPair) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    match dispatch(&words, blockchain, identity) {
        Ok(response) => response,
        Err(error) => format!("Error: {}", error),
    }
}

fn dispatch(
    words: &[&str],
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
) -> Result<String, Box<dyn Error>> {
    match words {
        ["balance"] => Ok(balance(blockchain, &identity.public_key)),
        ["balance", address] => Ok(balance(blockchain, &parse_public_key(address)?)),
        _ => Ok(String::from(USAGE)),
    }
}

fn balance(blockchain: &Mutex<Blockchain>, owner: &PublicKey) -> String {
    blockchain.lock().unwrap().get_balance(owner).to_string()
}

#[cfg(test)]
mod tests;
