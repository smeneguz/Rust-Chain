use std::{
    error::Error,
    sync::{
        mpsc::{self, Sender},
        Mutex,
    },
    time::Duration,
};

use chaincore::{
    blockchain::Blockchain,
    crypto::{crypto_hasher::CryptoHash, Hash, KeyPair, PublicKey},
    network::{payment_proof::PaymentStatus, PaymentQuery},
};

use crate::config::config::parse_public_key;

const QUERY_TIMEOUT: Duration = Duration::from_secs(10);
const USAGE: &str =
    "Available commands: balance [public key], send <public key> <amount> <fee>, verify <transaction hash>";

pub fn execute(
    line: &str,
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
    queries: &Sender<PaymentQuery>,
) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    match dispatch(&words, blockchain, identity, queries) {
        Ok(response) => response,
        Err(error) => format!("Error: {}", error),
    }
}

fn dispatch(
    words: &[&str],
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
    queries: &Sender<PaymentQuery>,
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
        ["verify", hash] => verify(queries, hash),
        _ => Ok(String::from(USAGE)),
    }
}

fn verify(queries: &Sender<PaymentQuery>, value: &str) -> Result<String, Box<dyn Error>> {
    let transaction_hash = Hash::from_bytes(&hex::decode(value)?).ok_or("Invalid hash length")?;
    let (reply, status) = mpsc::channel();

    queries.send(PaymentQuery {
        transaction_hash,
        reply,
    })?;

    Ok(match status.recv_timeout(QUERY_TIMEOUT)? {
        PaymentStatus::Confirmed { confirmations } => {
            format!("Payment confirmed, {} confirmations", confirmations)
        }
        PaymentStatus::NotFound => String::from("Payment not found"),
        PaymentStatus::InvalidProof => String::from("The peer sent an invalid proof"),
        PaymentStatus::NoPeers => String::from("No peer available"),
    })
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
