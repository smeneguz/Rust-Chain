use std::{
    error::Error,
    io::{self, BufRead},
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use chaincore::{
    blockchain::Blockchain,
    consensus::{
        consensus_algorithm::ConsensusAlgorithm, dummy_consensus::DummyConsensus,
        proof_of_authority::ProofOfAuthority, Consensus,
    },
    crypto::KeyPair,
    network::{start_network, NetworkSettings, INITIAL_SYNC_TIMEOUT},
};
use clap::Parser;

use crate::config::{
    config::{parse_public_key, Config},
    genesis::{ConsensusSettings, Genesis},
};

mod console;

#[derive(Parser, Debug)]
#[command()]
pub struct Args {
    /// The directory containing the configuration files of the node
    #[arg()]
    pub directory: String,
}

fn create_proof_of_authority(
    settings: &ConsensusSettings,
    key_pair: &KeyPair,
) -> Result<Option<ProofOfAuthority>, Box<dyn Error>> {
    let ConsensusSettings::Poa {
        block_time,
        validators,
    } = settings
    else {
        return Ok(None);
    };

    let mut poa = ProofOfAuthority::new(Duration::from_millis(*block_time));

    for validator in validators {
        poa.add_signer(&parse_public_key(validator)?);
    }

    poa.set_signer(key_pair);

    Ok(Some(poa))
}

fn start(args: &Args) -> Result<(), Box<dyn Error>> {
    let directory = Path::new(&args.directory);

    let config = Config::from_file(directory.join("config.json").to_str().unwrap())?;
    let genesis = Genesis::from_file(directory.join("genesis.json").to_str().unwrap())?;

    let key_pair = config.node_identity.key_pair()?;
    let blockchain = Arc::new(Mutex::new(Blockchain::from_genesis(
        &args.directory,
        genesis.block()?,
    )));

    let poa = create_proof_of_authority(&genesis.consensus, &key_pair)?;

    if let Some(poa) = &poa {
        let rules = poa.clone();

        blockchain
            .lock()
            .unwrap()
            .set_block_verifier(Box::new(move |block| rules.verify_block(block)));
    }

    blockchain
        .lock()
        .unwrap()
        .restore_from(&directory.join("chain.jsonl"))?;

    let synchronized = start_network(
        NetworkSettings {
            listen_address: format!("/ip4/{}/tcp/{}", config.host, config.port),
            peers: config.nodes.clone(),
        },
        Arc::clone(&blockchain),
        key_pair.public_key.clone(),
    );

    if !config.nodes.is_empty() {
        let _ = synchronized.recv_timeout(INITIAL_SYNC_TIMEOUT);
    }

    let mut consensus = Consensus::new();

    if let Some(poa) = poa {
        consensus.start_consensus(poa, Arc::clone(&blockchain));
    } else if let ConsensusSettings::Dummy { wait } = genesis.consensus {
        consensus.start_consensus(
            DummyConsensus::new(key_pair.clone(), Duration::from_millis(wait)),
            Arc::clone(&blockchain),
        );
    }

    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => println!("{}", console::execute(&line, &blockchain, &key_pair)),
            Err(error) => println!("Invalid input: {}", error),
        }
    }

    loop {
        thread::park();
    }
}

pub fn exec(args: &Args) {
    if let Err(error) = start(args) {
        println!("Unable to start the node: {}", error);
    }
}
