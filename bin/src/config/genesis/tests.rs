use chaincore::crypto::{backends::ActiveCryptoBackend, crypto_backend::CryptoBackend};

use crate::commands::create_config::with_genesis_identity;

use super::{ConsensusSettings, Genesis};

const TEMPLATE: &str = include_str!("../../../defaults/genesis.json");

fn create_genesis_file() -> String {
    with_genesis_identity(TEMPLATE, &ActiveCryptoBackend::generate_keypair())
}

#[test]
fn reads_the_consensus_engine() {
    let genesis: Genesis = serde_json::from_str(&create_genesis_file()).unwrap();

    assert!(matches!(
        genesis.consensus,
        ConsensusSettings::Dummy { wait: 500 }
    ));
}

#[test]
fn two_nodes_build_the_same_genesis_block_from_the_same_file() {
    let file = create_genesis_file();

    let first: Genesis = serde_json::from_str(&file).unwrap();
    let second: Genesis = serde_json::from_str(&file).unwrap();

    let first_block = first.block().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let second_block = second.block().unwrap();

    assert_eq!(first_block.hash, second_block.hash);
}

#[test]
fn collects_the_allocations_in_a_single_transaction() {
    let genesis: Genesis = serde_json::from_str(&create_genesis_file()).unwrap();

    let block = genesis.block().unwrap();

    assert_eq!(block.transactions.len(), 1);
    assert_eq!(block.transactions[0].outputs.len(), genesis.coinbase.len());
}

#[test]
fn reads_the_proof_of_authority_validators() {
    let genesis: Genesis = serde_json::from_str(
        r#"{
            "consensus": {
                "engine": "poa",
                "config": { "block_time": 1000, "validators": ["aa", "bb"] }
            },
            "timestamp": 0,
            "genesis_identity": { "public": "", "private": "" },
            "coinbase": []
        }"#,
    )
    .unwrap();

    let ConsensusSettings::Poa {
        block_time,
        validators,
    } = genesis.consensus
    else {
        panic!("Expected the proof of authority engine");
    };

    assert_eq!(block_time, 1000);
    assert_eq!(validators, vec!["aa", "bb"]);
}

#[test]
fn reads_the_proof_of_work_settings() {
    let settings: crate::config::genesis::ConsensusSettings = serde_json::from_str(
        r#"{ "engine": "pow", "config": { "difficulty": 12, "reward": 50, "block_time": 5000, "adjustment_interval": 10 } }"#,
    )
    .unwrap();

    assert!(matches!(
        settings,
        crate::config::genesis::ConsensusSettings::Pow {
            difficulty: 12,
            reward: 50,
            block_time: 5000,
            adjustment_interval: 10,
        }
    ));
}
