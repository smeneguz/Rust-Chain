use std::{error::Error, time::Duration};

use libp2p::{
    gossipsub, noise,
    request_response::{self, ProtocolSupport},
    swarm::NetworkBehaviour,
    tcp, yamux, StreamProtocol, Swarm, SwarmBuilder,
};
use serde::{Deserialize, Serialize};

use crate::block::Block;

use super::payment_proof::{PaymentProofRequest, PaymentProofResponse};

const IDLE_CONNECTION_TIMEOUT: Duration = Duration::from_secs(3600);
const MAX_MESSAGE_SIZE: usize = 8 * 1024 * 1024;
const SYNC_PROTOCOL: StreamProtocol = StreamProtocol::new("/rustchain/sync/1");
const PAYMENT_PROOF_PROTOCOL: StreamProtocol = StreamProtocol::new("/rustchain/payment-proof/1");

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SyncRequest {
    pub from_index: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SyncResponse {
    pub blocks: Vec<Block>,
}

#[derive(NetworkBehaviour)]
pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
    pub sync: request_response::json::Behaviour<SyncRequest, SyncResponse>,
    pub payment_proof: request_response::json::Behaviour<PaymentProofRequest, PaymentProofResponse>,
}

pub fn create_swarm() -> Result<Swarm<NodeBehaviour>, Box<dyn Error>> {
    let swarm = SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| {
            let config = gossipsub::ConfigBuilder::default()
                .max_transmit_size(MAX_MESSAGE_SIZE)
                .build()?;

            let gossipsub = gossipsub::Behaviour::new(
                gossipsub::MessageAuthenticity::Signed(key.clone()),
                config,
            )?;

            let sync = request_response::json::Behaviour::new(
                [(SYNC_PROTOCOL, ProtocolSupport::Full)],
                request_response::Config::default(),
            );

            let payment_proof = request_response::json::Behaviour::new(
                [(PAYMENT_PROOF_PROTOCOL, ProtocolSupport::Full)],
                request_response::Config::default(),
            );

            Ok(NodeBehaviour {
                gossipsub,
                sync,
                payment_proof,
            })
        })?
        .with_swarm_config(|config| config.with_idle_connection_timeout(IDLE_CONNECTION_TIMEOUT))
        .build();

    Ok(swarm)
}

#[cfg(test)]
mod tests;
