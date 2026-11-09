# Node

## Binary

The `chaincore` library holds the blockchain logic. The `rustchain` binary handles what belongs to a single process: command line arguments, configuration files and user messages. Each command lives in its own module and exposes `Args` and `exec`.

## Identity

`create-config` generates the key pair of a node and writes it, hex encoded, in the `node_identity` field of `config.json`. The key pair stays the same across restarts.

`Config` reads `config.json`, and `NodeIdentity::key_pair` converts the hex strings into a `KeyPair`.

## Genesis

The genesis file must be identical on every node. `Genesis::block` builds the first block from it with `Block::genesis`, which takes a fixed timestamp instead of the clock and collects every allocation in one coinbase transaction, so that every node computes the same hash. `genesis_identity` is a key pair dedicated to the genesis block and published in the file; it grants no rights over later blocks.

## Persistence

The node appends every block added to the chain to `chain.jsonl`, in its configuration directory, one JSON line per block. At startup it applies those blocks with `Blockchain::add_block` on top of the genesis block, so they go through the same checks as any other block, and it refuses to start if one of them is rejected or does not attach to the chain. A last line without its newline comes from a write that was interrupted, and is removed from the file. After a reorganization the file is rewritten to a temporary file and renamed over the original, so that it always holds a complete chain. Balances are rebuilt from the blocks, and the mempool is not stored.

## Running a node

`rustchain run <directory>` reads `config.json` and `genesis.json` from the directory, builds the chain from the genesis block and starts the engine named in the genesis file. Set `RUST_LOG=info` to see the blocks being added.

The Proof of Authority engine is selected with `"engine": "poa"`. Its configuration holds `block_time`, in milliseconds, and the hex encoded public keys of the `validators`. A node whose identity is not listed runs without producing blocks.

## Console

While the node runs, the main thread reads commands from standard input and shares the chain with the consensus thread through the same mutex. If standard input closes, the node keeps running.

`balance` prints the balance of the node identity, and `balance <public key>` the balance of any key.

`verify <transaction hash>` asks a connected peer for a proof of payment, described in `light-client.md`.

`send <public key> <amount> <fee>` builds a transfer from the outputs of the node identity and adds it to the mempool. The amounts move when a block includes the transaction. Any excess over `amount + fee` returns to the sender as change. The mempool holds at most one pending transaction per output, so a second transfer that needs an output already reserved is rejected until a block includes the first one.

The Proof of Work engine is selected with `"engine": "pow"`. Its configuration holds the initial `difficulty`, in leading zero bits, the `reward` of each block, the target `block_time` in milliseconds and the `adjustment_interval` in blocks. A node with `"mining": false` in `config.json` verifies and relays blocks without mining.
