# Node

## Binary

The `chaincore` library holds the blockchain logic. The `rustchain` binary handles what belongs to a single process: command line arguments, configuration files and user messages. Each command lives in its own module and exposes `Args` and `exec`.

## Identity

`create-config` generates the key pair of a node and writes it, hex encoded, in the `node_identity` field of `config.json`. The key pair stays the same across restarts.

`Config` reads `config.json`, and `NodeIdentity::key_pair` converts the hex strings into a `KeyPair`.
