use std::error::Error;

use libp2p::{futures::StreamExt, swarm::SwarmEvent, Swarm};
use log::info;

use super::{
    swarm::{create_swarm, NodeBehaviour},
    NetworkSettings,
};

pub struct Network {
    swarm: Swarm<NodeBehaviour>,
}

impl Network {
    pub fn new(settings: NetworkSettings) -> Result<Self, Box<dyn Error>> {
        let mut swarm = create_swarm()?;

        swarm.listen_on(settings.listen_address.parse()?)?;

        for peer in &settings.peers {
            swarm.dial(peer.parse::<libp2p::Multiaddr>()?)?;
        }

        Ok(Self { swarm })
    }

    pub async fn run(mut self) {
        loop {
            match self.swarm.select_next_some().await {
                SwarmEvent::NewListenAddr { address, .. } => {
                    info!("Listening on {}", address);
                }
                SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                    info!("Connected to peer {}", peer_id);
                }
                _ => {}
            }
        }
    }
}
