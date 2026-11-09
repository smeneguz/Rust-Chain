# Network

## Wire format

Transactions and blocks travel as JSON, and a block carries its transactions inline. Hashes, public keys and signatures are hex encoded strings, through the `serde(with)` helpers in `crypto::serialization`. Every client must produce the same field names, because a node can only understand the messages it can decode.

The fields carry the values computed by the sender. Decoding builds the value without recalculating any of them.
