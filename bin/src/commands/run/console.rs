use std::{error::Error, sync::Mutex};

use chaincore::{
    blockchain::Blockchain,
    crypto::{KeyPair, PublicKey},
};

use crate::config::config::parse_public_key;

const USAGE: &str = "Available commands: balance [public key], send <public key> <amount> <fee>";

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
        ["send", recipient, amount, fee] => Ok(send(
            blockchain,
            identity,
            &parse_public_key(recipient)?,
            amount.parse()?,
            fee.parse()?,
        )),
        _ => Ok(String::from(USAGE)),
    }
}

fn balance(blockchain: &Mutex<Blockchain>, owner: &PublicKey) -> String {
    blockchain.lock().unwrap().get_balance(owner).to_string()
}

fn send(
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
    recipient: &PublicKey,
    amount: u64,
    fee: u64,
) -> String {
    let mut blockchain = blockchain.lock().unwrap();

    let Some(transaction) = blockchain.create_transfer(identity, recipient, amount, fee) else {
        return String::from("Unable to create the transfer: insufficient funds");
    };

    let hash = transaction.print_hash();

    if !blockchain.add_transaction(transaction) {
        return format!("Transaction {} rejected", hash);
    }

    format!("Transaction {} added to the mempool", hash)
}

#[cfg(test)]
mod tests;
