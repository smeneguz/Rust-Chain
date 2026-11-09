# Network

## Wire format

Transactions and blocks travel as JSON, and a block carries its transactions inline. Hashes, public keys and signatures are hex encoded strings, through the `serde(with)` helpers in `crypto::serialization`. Every client must produce the same field names, because a node can only understand the messages it can decode.

The fields carry the values computed by the sender. Decoding builds the value without recalculating any of them.

## Node

`start_network` runs libp2p in its own thread with a Tokio runtime, next to the consensus thread and the console. The swarm uses TCP, Noise and Yamux. Each run has a new libp2p identity, separate from the identity that signs blocks.

The node listens on `/ip4/<host>/tcp/<port>`, from `config.json`, and dials every multiaddress in `nodes`.
