---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 14

The network: libp2p, connection and transactions

---

## From the node to the network

An isolated node produces blocks that no one else can see, and the transactions it receives remain in its mempool.

To connect multiple nodes, the following must be defined:

- The format in which data travels over the network;
- The way in which nodes connect to each other;
- The propagation of transactions and blocks;
- The retrieval of blocks by a node that connects late.

---

## A common format

Two nodes can communicate only if they interpret data in the same way, and this also holds when their code was written by different people.

The message format is therefore part of the **protocol** of the blockchain, on a par with the consensus rules.

On the network, the implementation uses the same **JSON** with which it keeps blocks on disk: hashes, public keys, and signatures are hexadecimal strings, and the types involved are already convertible.

---

## A common format

```json
{
	"hash": "6adab62e...",
	"inputs": [
		{
			"previous_tx_hash": "0a007951...",
			"output_index": 0,
			"signature": "c841bb45...",
			"public_key": "8693115e..."
		}
	],
	"outputs": [
		{ "recipient": "cdcdcdcd...", "amount": 30 }
	],
	"coinbase_block_index": null
}
```

---

## libp2p

Building a network layer for a blockchain is a complex task: aspects such as peer discovery, connections, message transmission, and security must be handled.

To simplify this process, a library such as libp2p can be used, which provides a modular framework for building peer-to-peer networks.

---

## libp2p

[libp2p](https://libp2p.io/) is an open-source library originally created for IPFS that has evolved into a standalone networking stack, and it offers tools and protocols for building peer-to-peer networks.

It is available in several programming languages, including JavaScript, Go, and Rust, and is designed to be flexible and modular: developers can choose the components best suited to their needs.

---

## libp2p

To use libp2p effectively, its main components must be understood:

- **Addressing**, that is, how peers identify themselves and connect to each other;
- **Protocols**, which define the rules for communication between peers;
- **Transport**, which concerns the means through which messages are transmitted (for example TCP, WebSockets, etc.);
- **Routing**, which handles the routing of messages between peers;
- **Security**, which includes the measures to protect the network from attacks and ensure data privacy.

---

## libp2p

Although it is a necessary and very complex component of a blockchain network, the network layer is used mainly for communication between nodes and is not directly involved in validating transactions or creating blocks.

The security and cryptography mechanisms implemented at this level are therefore not necessarily the same as those used in the rest of the blockchain, and they can be designed independently to meet the specific needs of the network.

---

## Addressing

libp2p is designed to work flexibly over different types of networks and transport protocols, and for this reason it uses an addressing system based on the concept of `multiaddress`, often abbreviated as `multiaddr`.

A multiaddress encodes in a string a "path" that a peer can use to connect to another peer, and includes information about the transport protocol, the IP address, the port, and other details required to establish a connection.

For example, `/ip4/192.168.0.1/udp/123` indicates an IPv4 address, with the UDP protocol and port 123. The paths in a multiaddress are separated by `/`.

---

## Addressing

The use of multiaddresses makes it possible to _compose_ within a single address all the information required to connect to a peer, regardless of the transport protocol used.

This makes libp2p very flexible, as it allows different transport protocols (such as TCP, WebSockets, QUIC, etc.) to be used without changing the way peers identify themselves or connect to each other.

---

## Addressing

Every _peer_ in a libp2p network is identified by a `PeerId`, a unique identifier generated from a public key.

The `PeerId` identifies peers within the network and makes it possible to establish secure connections between them, because the public key from which the `PeerId` is derived makes it possible to verify the identity of the peer and ensure the security of communications.

This PeerId is included in the multiaddress: for example, `/ip4/192.168.0.1/udp/123/p2p/QmYyQSo1c1Ym7orWxLYvCrM2EmxFTANf8wXmmE7DWjhx5N` indicates an IPv4 address, with the UDP protocol, port 123, and PeerId `QmYyQSo1c1Ym7orWxLYvCrM2EmxFTANf8wXmmE7DWjhx5N`.

---

## Addressing

PeerIds are derived from a public key and are represented in **base58** format, the same format used for Bitcoin addresses.

Within a multiaddress, the PeerId is represented by the prefix `/p2p/`, followed by the PeerId itself.

To communicate with other peers, each node must know their PeerId and the corresponding multiaddress, the latter of which can be obtained through peer discovery mechanisms or by manual configuration.

---

## Protocols

Within libp2p, the concept of protocol is used to define abstractions such as _transport_, _peer identity_, or _addressing_.

In addition to the built-in protocols, an application that uses libp2p often defines custom protocols to handle specific features or message types within the network.

---

## Protocols

A protocol has a few main characteristics:

- A **Protocol ID**, that is, a unique string that identifies the protocol within the network. For example, a protocol might have a Protocol ID such as `/myapp/1.0.0`.
- A **Handler**, that is, a function called when a peer receives a message that uses that protocol. The handler processes the message and, if necessary, responds to the peer.
- A **Stream**, that is, a bidirectional communication channel established between peers when they use a protocol.

---

## Protocols

When a communication stream is opened between two nodes, libp2p negotiates the protocol by sending the id of the protocol to be used: if the remote peer does not support that protocol, it responds `na`, and the party that opened the stream can propose another; otherwise the peer responds with the id of the protocol itself to confirm that it is supported; this process is called _protocol negotiation_.

---

## Protocols

A protocol can be registered in two ways:

- Directly, that is, by registering a handler for a specific protocol id;
- Dynamically, available in some implementations of libp2p, that is, by registering a handler for a protocol id and a _match_ function, which will be used in the case of an inexact match between the negotiated protocol id and the registered one. The match function makes it possible to handle situations in which multiple versions of a protocol are to be supported, for example `/myapp/1.0.0` and `/myapp/2.0.0`, without having to register a handler for each specific version.

---

## Transport

Transport is the means through which messages are transmitted between peers within a libp2p network.

libp2p supports several transport protocols, including TCP, WebSockets, QUIC, and others, and leaves developers to choose the most suitable protocol.

The most common choice is TCP, which offers guarantees of reliability and ordering in message transmission, but in some cases it may be preferable to use QUIC, based on UDP, depending on the specific needs of the application.

---

## Routing

Routing is the process through which a peer locates the other peers of a libp2p network and the way to reach them.

In libp2p the most common routing algorithm is Kademlia, a distributed algorithm based on a data structure called a _Distributed Hash Table_ (DHT).

Since the network is empty when it starts, peers must connect to other already _known_ peers in order to discover further peers and build their routing tables. This process is called _bootstrapping_.

---

## Security

libp2p incorporates the cryptographic mechanisms required to verify the identity of peers and ensure the security of communications between them.

libp2p does not, however, include a defense mechanism against _Sybil_ or _Eclipse_ attacks.

---

## Security

In a Sybil attack, the attacker creates multiple false identities (or "Sybils") in an attempt to influence or manipulate the network, for example by creating false nodes with which to gain control of the network or propagate false information.

In an Eclipse attack, the attacker tries to isolate a node or a group of nodes within the network, preventing them from communicating with other legitimate peers and controlling all communications into and out of those nodes.

---

## Security

Sybil and Eclipse attacks can be mitigated with authentication and reputation mechanisms within the network, for example with voting or reputation systems that identify and isolate malicious nodes. These mechanisms are not among the security mechanisms built into libp2p, and they must be implemented at the application level if the network is to be protected from these attacks.

---

## The Switch

One of the main components of libp2p is the _Switch_, also known as the _Swarm_, which manages connections between peers, message routing, and protocol negotiation.

An application that uses libp2p interacts mainly with the Switch, which provides an interface for sending and receiving messages, managing connections, and negotiating protocols.

---

## The libp2p node

The library is added to the `chaincore` package, together with Tokio:

```bash
cargo add -p chaincore libp2p --features gossipsub,json,macros,noise,request-response,tcp,tokio,yamux
cargo add -p chaincore tokio --features full
```

---

## The behaviour

A node must speak several protocols. The `NetworkBehaviour` macro combines in a struct the behaviours the node uses, and generates an enum with the events of each of them:

```rust
#[derive(NetworkBehaviour)]
pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
}
```

The **gossipsub** protocol, described later, propagates messages among the interested nodes.

---

## Creating the Swarm

```rust
pub fn create_swarm() -> Result<Swarm<NodeBehaviour>, Box<dyn Error>> {
    let swarm = SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_tcp(
            tcp::Config::default(),
            noise::Config::new,
            yamux::Config::default,
        )?
        .with_behaviour(|key| {
            // ...
        })?
        .with_swarm_config(|config| {
            config.with_idle_connection_timeout(IDLE_CONNECTION_TIMEOUT)
        })
        .build();

    Ok(swarm)
}
```

The identity created by `with_new_identity` concerns only the network level and is distinct from the key pair that signs blocks.

---

## Creating the Swarm

The closure receives the key of the peer, which gossipsub uses to sign messages. The maximum size is increased, since a block can contain many transactions:

```rust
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
```

---

## The configuration

The `config.json` file indicates the address on which the node listens and the multiaddresses of the peers to connect to at startup:

```json
{
	"port": 23102,
	"host": "127.0.0.1",
	"nodes": ["/ip4/127.0.0.1/tcp/23101"]
}
```

It is not necessary to list all the nodes: it is sufficient for each node to be connected to the rest of the network through at least one peer.

---

## A thread for the network

Consensus and the console use blocking code, whereas libp2p is asynchronous. The network therefore runs in a dedicated thread, which owns its Tokio runtime:

```rust
pub fn start_network(settings: NetworkSettings) {
    thread::spawn(move || {
        let runtime = Runtime::new()
            .expect("Unable to start the network runtime");

        runtime.block_on(async move {
            match Network::new(settings) {
                Ok(network) => network.run().await,
                Err(error) => error!("Unable to start the network: {}", error),
            }
        });
    });
}
```

---

## Starting the network

The `NetworkSettings` struct contains the `listen_address` string and the `peers` vector of strings. The `Network` struct creates the Swarm, starts listening, and connects to the specified peers:

```rust
pub fn new(settings: NetworkSettings) -> Result<Self, Box<dyn Error>> {
    let mut swarm = create_swarm()?;

    swarm.listen_on(settings.listen_address.parse()?)?;

    for peer in &settings.peers {
        swarm.dial(peer.parse::<Multiaddr>()?)?;
    }

    Ok(Self { swarm })
}
```

---

## The event loop

The `run` method waits for the events produced by the Swarm, with the `select_next_some` method of the `libp2p::futures::StreamExt` trait:

```rust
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
```

---

## Exercise

- Create the `network` module with `NetworkSettings`, `start_network`, `create_swarm`, and `Network`, with an `IDLE_CONNECTION_TIMEOUT` of one hour and a `MAX_MESSAGE_SIZE` of 8 MiB;
- Start the network from the `run` command, listening on `/ip4/<host>/tcp/<port>` and connecting to the `nodes` in the configuration;
- Create the configuration of two nodes with different ports, leaving `nodes` empty in the first and adding its address to the `nodes` of the second;
- Start the first node and then the second with `RUST_LOG=info`, and verify that they connect.

---

## Message propagation

A transaction must reach all nodes, including those to which the sender is not connected. The **gossipsub** protocol adopts the _publish-subscribe_ model:

- Messages are published on a **topic**, identified by a name;
- A node receives the messages of the topics to which it has subscribed;
- Each node forwards the messages received to some of the peers subscribed to the same topic, and discards those already seen.

A message thus propagates from node to node, without the sender needing to know the entire network.

---

## Subscribing to topics

The node subscribes to a topic dedicated to transactions:

```rust
let transactions_topic = IdentTopic::new(TRANSACTIONS_TOPIC);

swarm
    .behaviour_mut()
    .gossipsub
    .subscribe(&transactions_topic)?;
```

The `behaviour_mut` method provides access to the protocols contained in the Swarm.

---

## Announcing transactions

The console adds transactions to the mempool without knowing that the network exists. The node can therefore check the mempool at regular intervals and announce the new transactions.

The `tokio::select!` construct waits on multiple operations simultaneously and executes the branch of the first one to complete:

```rust
let mut announcements = interval(ANNOUNCE_INTERVAL);

loop {
    tokio::select! {
        event = self.swarm.select_next_some() => self.handle_event(event),
        _ = announcements.tick() => self.announce_transactions(),
    }
}
```

---

## Announcing transactions

The `known_transactions` set contains the transactions already sent or received, so that they are not announced more than once:

```rust
for entry in entries {
    if self.known_transactions.contains(&entry.tx.hash) {
        continue;
    }

    let data = serde_json::to_vec(&entry.tx)
        .expect("Unable to encode a transaction");

    if self.publish(self.transactions_topic.clone(), data) {
        self.known_transactions.insert(entry.tx.hash);
    }
}
```

---

## Publishing

Publishing fails if no peer is subscribed to the topic. In this case the transaction is not marked as announced and the attempt is repeated at the next check:

```rust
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
```

---

## Receiving transactions

A message can be produced by any client, so its decoding can fail. A decoded transaction is added to the mempool of the node:

```rust
fn receive_transaction(&mut self, data: &[u8]) {
    let Ok(transaction) = serde_json::from_slice::<Transaction>(data) else {
        warn!("Received a transaction that cannot be decoded");
        return;
    };

    self.known_transactions.insert(transaction.hash);
    self.blockchain.lock().unwrap().add_transaction(transaction);
}
```

---

## Exercise

- Pass the shared blockchain to `start_network` and `Network::new`;
- Subscribe the node to the transactions topic and implement `announce_transactions`, `publish`, and `receive_transaction`, with an `ANNOUNCE_INTERVAL` of 100 ms and the `rustchain-transactions` topic;
- Handle the `gossipsub::Event::Message` event in `handle_event`;
- Write a test that starts two nodes, adds a transaction to the mempool of the first, and waits for it to arrive in the mempool of the second;
- Copy the same genesis file to both nodes, run the `send` command on one of them, and observe the logs of the other with `RUST_LOG=debug`.

---

## Open questions

The nodes connect and exchange transactions. Still to be addressed:

- The propagation of the blocks produced;
- The retrieval of blocks by a node that connects late.
