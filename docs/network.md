# Network

## Wire format

Transactions and blocks travel as JSON, and a block carries its transactions inline. Hashes, public keys and signatures are hex encoded strings, through the `serde(with)` helpers in `crypto::serialization`. Every client must produce the same field names, because a node can only understand the messages it can decode.

The fields carry the values computed by the sender. Decoding builds the value without recalculating any of them.

## Node

`start_network` runs libp2p in its own thread with a Tokio runtime, next to the consensus thread and the console. The swarm uses TCP, Noise and Yamux. Each run has a new libp2p identity, separate from the identity that signs blocks.

The node listens on `/ip4/<host>/tcp/<port>`, from `config.json`, and dials every multiaddress in `nodes`.

Each outgoing connection uses a fresh source port (`DialOpts::allocate_new_port`) instead of reusing the listening port. A node restarted immediately can then reconnect while the previous TCP connection is still closing. Peers are dialed only at startup.

## Transaction propagation

Nodes share transactions on the gossipsub topic `rustchain-transactions`. Every `ANNOUNCE_INTERVAL` the node publishes the mempool entries it has not sent or received yet. An entry stays unannounced while no peer is subscribed, so a transaction created before the first connection still reaches the network.

## Block propagation

Each node publishes the blocks it has produced on the topic `rustchain-blocks`, and gossipsub forwards them to the rest of the network. A received block goes through `Blockchain::add_block`. Blocks wait to be announced while no peer is subscribed.

## Synchronization

A node asks a peer for the blocks it is missing through the request-response protocol `/rustchain/sync/1`, when the connection is established and when a gossiped block has an unknown parent. A request starts `SYNC_OVERLAP` blocks below the local tip, so that the answer connects to a common ancestor even when the two chains differ. A response holds up to `MAX_BLOCKS_PER_BATCH` blocks, and a full response that advanced the chain is followed by another request. The blocks of a response are added while holding the chain lock, so that the consensus thread does not produce on a partial state.

A node with configured peers starts the consensus only after its first complete synchronization, or after `INITIAL_SYNC_TIMEOUT` if no peer answers. Each validator lists the other validators in `nodes`, because a node dials its peers only at startup. A validator that has lost its stored chain and cannot reach any peer starts from the genesis block, and can produce blocks that the others do not have.
