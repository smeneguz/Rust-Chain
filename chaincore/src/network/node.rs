use std::{
    collections::HashSet,
    error::Error,
    sync::{Arc, Mutex},
    time::Duration,
};

use libp2p::{
    futures::StreamExt,
    gossipsub::{self, IdentTopic},
    swarm::SwarmEvent,
    Multiaddr, Swarm,
};
use log::{info, warn};
use tokio::time::interval;

use crate::{blockchain::Blockchain, crypto::Hash, transaction::Transaction};

use super::{
    swarm::{create_swarm, NodeBehaviour, NodeBehaviourEvent},
    NetworkSettings,
};

const ANNOUNCE_INTERVAL: Duration = Duration::from_millis(100);
const TRANSACTIONS_TOPIC: &str = "rustchain-transactions";

pub struct Network {
    swarm: Swarm<NodeBehaviour>,
    blockchain: Arc<Mutex<Blockchain>>,
    transactions_topic: IdentTopic,
    known_transactions: HashSet<Hash>,
}

impl Network {
    pub fn new(
        settings: NetworkSettings,
        blockchain: Arc<Mutex<Blockchain>>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut swarm = create_swarm()?;
        let transactions_topic = IdentTopic::new(TRANSACTIONS_TOPIC);

        swarm
            .behaviour_mut()
            .gossipsub
            .subscribe(&transactions_topic)?;

        swarm.listen_on(settings.listen_address.parse()?)?;

        for peer in &settings.peers {
            swarm.dial(peer.parse::<Multiaddr>()?)?;
        }

        Ok(Self {
            swarm,
            blockchain,
            transactions_topic,
            known_transactions: HashSet::new(),
        })
    }

    pub async fn run(mut self) {
        let mut announcements = interval(ANNOUNCE_INTERVAL);

        loop {
            tokio::select! {
                event = self.swarm.select_next_some() => self.handle_event(event),
                _ = announcements.tick() => self.announce_transactions(),
            }
        }
    }

    fn handle_event(&mut self, event: SwarmEvent<NodeBehaviourEvent>) {
        match event {
            SwarmEvent::NewListenAddr { address, .. } => {
                info!("Listening on {}", address);
            }
            SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                info!("Connected to peer {}", peer_id);
            }
            SwarmEvent::Behaviour(NodeBehaviourEvent::Gossipsub(gossipsub::Event::Message {
                message,
                ..
            })) => self.handle_message(message),
            _ => {}
        }
    }

    fn handle_message(&mut self, message: gossipsub::Message) {
        if message.topic == self.transactions_topic.hash() {
            self.receive_transaction(&message.data);
        }
    }

    fn receive_transaction(&mut self, data: &[u8]) {
        let Ok(transaction) = serde_json::from_slice::<Transaction>(data) else {
            warn!("Received a transaction that cannot be decoded");
            return;
        };

        self.known_transactions.insert(transaction.hash);
        self.blockchain.lock().unwrap().add_transaction(transaction);
    }

    fn announce_transactions(&mut self) {
        let entries = self
            .blockchain
            .lock()
            .unwrap()
            .get_mempool()
            .get_pending_entries();

        for entry in entries {
            if self.known_transactions.contains(&entry.tx.hash) {
                continue;
            }

            let data = serde_json::to_vec(&entry.tx).expect("Unable to encode a transaction");

            if self.publish(self.transactions_topic.clone(), data) {
                self.known_transactions.insert(entry.tx.hash);
            }
        }
    }

    fn publish(&mut self, topic: IdentTopic, data: Vec<u8>) -> bool {
        match self.swarm.behaviour_mut().gossipsub.publish(topic, data) {
            Ok(_) => true,
            Err(gossipsub::PublishError::NoPeersSubscribedToTopic) => false,
            Err(error) => {
                warn!("Unable to publish a message: {}", error);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests;
