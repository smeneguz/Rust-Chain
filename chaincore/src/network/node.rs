use std::{
    collections::{HashMap, HashSet},
    error::Error,
    sync::{
        mpsc::{Receiver, Sender},
        Arc, Mutex,
    },
    time::Duration,
};

use libp2p::{
    futures::StreamExt,
    gossipsub::{self, IdentTopic},
    request_response::{self, OutboundRequestId, ResponseChannel},
    swarm::{dial_opts::DialOpts, SwarmEvent},
    Multiaddr, PeerId, Swarm,
};
use log::{info, warn};
use tokio::time::interval;

use crate::{
    block::Block,
    blockchain::Blockchain,
    crypto::{Hash, PublicKey},
    transaction::Transaction,
};

use super::payment_proof::{
    create_payment_proof, verify_payment, PaymentProofRequest, PaymentProofResponse, PaymentStatus,
};
use super::{
    swarm::{create_swarm, NodeBehaviour, NodeBehaviourEvent, SyncRequest, SyncResponse},
    NetworkSettings, PaymentQuery,
};

const ANNOUNCE_INTERVAL: Duration = Duration::from_millis(100);
const TRANSACTIONS_TOPIC: &str = "rustchain-transactions";
const BLOCKS_TOPIC: &str = "rustchain-blocks";
const MAX_BLOCKS_PER_BATCH: usize = 256;
const SYNC_OVERLAP: u32 = 64;

pub struct Network {
    swarm: Swarm<NodeBehaviour>,
    blockchain: Arc<Mutex<Blockchain>>,
    identity: PublicKey,
    transactions_topic: IdentTopic,
    blocks_topic: IdentTopic,
    known_transactions: HashSet<Hash>,
    last_announced_block: u32,
    synchronized: Sender<()>,
    payment_queries: Receiver<PaymentQuery>,
    pending_queries: HashMap<OutboundRequestId, PaymentQuery>,
}

impl Network {
    pub fn new(
        settings: NetworkSettings,
        blockchain: Arc<Mutex<Blockchain>>,
        identity: PublicKey,
        synchronized: Sender<()>,
        payment_queries: Receiver<PaymentQuery>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut swarm = create_swarm()?;
        let transactions_topic = IdentTopic::new(TRANSACTIONS_TOPIC);
        let blocks_topic = IdentTopic::new(BLOCKS_TOPIC);
        let last_announced_block = blockchain.lock().unwrap().current_index();

        swarm
            .behaviour_mut()
            .gossipsub
            .subscribe(&transactions_topic)?;
        swarm.behaviour_mut().gossipsub.subscribe(&blocks_topic)?;

        swarm.listen_on(settings.listen_address.parse()?)?;

        for peer in &settings.peers {
            // A fresh source port also permits reconnecting immediately after
            // a restart, while the previous TCP connection is still closing.
            swarm.dial(
                DialOpts::unknown_peer_id()
                    .address(peer.parse::<Multiaddr>()?)
                    .allocate_new_port()
                    .build(),
            )?;
        }

        Ok(Self {
            swarm,
            blockchain,
            identity,
            transactions_topic,
            blocks_topic,
            known_transactions: HashSet::new(),
            last_announced_block,
            synchronized,
            payment_queries,
            pending_queries: HashMap::new(),
        })
    }

    pub async fn run(mut self) {
        let mut announcements = interval(ANNOUNCE_INTERVAL);

        loop {
            tokio::select! {
                event = self.swarm.select_next_some() => self.handle_event(event),
                _ = announcements.tick() => {
                    self.announce_blocks();
                    self.announce_transactions();
                    self.send_payment_queries();
                }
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
                self.request_sync(peer_id);
            }
            SwarmEvent::Behaviour(NodeBehaviourEvent::Gossipsub(gossipsub::Event::Message {
                propagation_source,
                message,
                ..
            })) => self.handle_message(propagation_source, message),
            SwarmEvent::Behaviour(NodeBehaviourEvent::Sync(request_response::Event::Message {
                peer,
                message,
                ..
            })) => match message {
                request_response::Message::Request {
                    request, channel, ..
                } => self.answer_sync(request, channel),
                request_response::Message::Response { response, .. } => {
                    self.receive_sync(peer, response)
                }
            },
            SwarmEvent::Behaviour(NodeBehaviourEvent::PaymentProof(event)) => {
                self.handle_payment_proof_event(event)
            }
            _ => {}
        }
    }

    fn handle_payment_proof_event(
        &mut self,
        event: request_response::Event<PaymentProofRequest, PaymentProofResponse>,
    ) {
        match event {
            request_response::Event::Message {
                message:
                    request_response::Message::Request {
                        request, channel, ..
                    },
                ..
            } => self.answer_payment_query(request, channel),
            request_response::Event::Message {
                message:
                    request_response::Message::Response {
                        request_id,
                        response,
                    },
                ..
            } => self.receive_payment_proof(request_id, response),
            request_response::Event::OutboundFailure { request_id, .. } => {
                if let Some(query) = self.pending_queries.remove(&request_id) {
                    let _ = query.reply.send(PaymentStatus::NoPeers);
                }
            }
            _ => {}
        }
    }

    fn send_payment_queries(&mut self) {
        while let Ok(query) = self.payment_queries.try_recv() {
            let Some(peer) = self.swarm.connected_peers().next().copied() else {
                let _ = query.reply.send(PaymentStatus::NoPeers);
                continue;
            };

            let request = PaymentProofRequest {
                transaction_hash: query.transaction_hash,
            };
            let request_id = self
                .swarm
                .behaviour_mut()
                .payment_proof
                .send_request(&peer, request);

            self.pending_queries.insert(request_id, query);
        }
    }

    fn answer_payment_query(
        &mut self,
        request: PaymentProofRequest,
        channel: ResponseChannel<PaymentProofResponse>,
    ) {
        let response =
            create_payment_proof(&self.blockchain.lock().unwrap(), &request.transaction_hash);

        if self
            .swarm
            .behaviour_mut()
            .payment_proof
            .send_response(channel, response)
            .is_err()
        {
            warn!("Unable to answer a payment query");
        }
    }

    fn receive_payment_proof(
        &mut self,
        request_id: OutboundRequestId,
        response: PaymentProofResponse,
    ) {
        let Some(query) = self.pending_queries.remove(&request_id) else {
            return;
        };

        let genesis_hash = self
            .blockchain
            .lock()
            .unwrap()
            .get_blocks_from(0, 1)
            .first()
            .map(|block| block.hash);

        let status = match genesis_hash {
            Some(hash) => verify_payment(&hash, &query.transaction_hash, &response),
            None => PaymentStatus::InvalidProof,
        };

        let _ = query.reply.send(status);
    }

    fn handle_message(&mut self, source: PeerId, message: gossipsub::Message) {
        if message.topic == self.transactions_topic.hash() {
            self.receive_transaction(&message.data);
        } else if message.topic == self.blocks_topic.hash() {
            self.receive_block(source, &message.data);
        }
    }

    fn request_sync(&mut self, peer: PeerId) {
        let current_index = self.blockchain.lock().unwrap().current_index();
        let from_index = current_index.saturating_sub(SYNC_OVERLAP) + 1;

        self.swarm
            .behaviour_mut()
            .sync
            .send_request(&peer, SyncRequest { from_index });
    }

    fn answer_sync(&mut self, request: SyncRequest, channel: ResponseChannel<SyncResponse>) {
        let blocks = self
            .blockchain
            .lock()
            .unwrap()
            .get_blocks_from(request.from_index, MAX_BLOCKS_PER_BATCH);

        if self
            .swarm
            .behaviour_mut()
            .sync
            .send_response(channel, SyncResponse { blocks })
            .is_err()
        {
            warn!("Unable to answer a synchronization request");
        }
    }

    fn receive_sync(&mut self, peer: PeerId, response: SyncResponse) {
        let is_full = response.blocks.len() == MAX_BLOCKS_PER_BATCH;

        let advanced = {
            let mut blockchain = self.blockchain.lock().unwrap();
            let before = blockchain.current_index();

            for block in response.blocks {
                blockchain.add_block(block);
            }

            blockchain.current_index() > before
        };

        if is_full && advanced {
            self.request_sync(peer);
        } else {
            let _ = self.synchronized.send(());
        }
    }

    fn receive_block(&mut self, source: PeerId, data: &[u8]) {
        let Ok(block) = serde_json::from_slice::<Block>(data) else {
            warn!("Received a block that cannot be decoded");
            return;
        };

        let is_missing_parent = {
            let mut blockchain = self.blockchain.lock().unwrap();
            let is_missing_parent = !blockchain.has_block(&block.previous_block_hash);

            blockchain.add_block(block);

            is_missing_parent
        };

        if is_missing_parent {
            self.request_sync(source);
        }
    }

    fn announce_blocks(&mut self) {
        let blocks = {
            let blockchain = self.blockchain.lock().unwrap();

            self.last_announced_block = self.last_announced_block.min(blockchain.current_index());

            blockchain.get_blocks_from(self.last_announced_block + 1, MAX_BLOCKS_PER_BATCH)
        };

        for block in blocks {
            if block.author == self.identity {
                let data = serde_json::to_vec(&block).expect("Unable to encode a block");

                if !self.publish(self.blocks_topic.clone(), data) {
                    return;
                }
            }

            self.last_announced_block = block.index;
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
