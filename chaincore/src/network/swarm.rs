use std::{error::Error, time::Duration};

use libp2p::{gossipsub, noise, swarm::NetworkBehaviour, tcp, yamux, Swarm, SwarmBuilder};

const IDLE_CONNECTION_TIMEOUT: Duration = Duration::from_secs(3600);
const MAX_MESSAGE_SIZE: usize = 8 * 1024 * 1024;

#[derive(NetworkBehaviour)]
pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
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

            Ok(NodeBehaviour { gossipsub })
        })?
        .with_swarm_config(|config| config.with_idle_connection_timeout(IDLE_CONNECTION_TIMEOUT))
        .build();

    Ok(swarm)
}

#[cfg(test)]
mod tests;
