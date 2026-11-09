# Light client

A Merkle tree commits to the list of transactions of a block with a single hash, the root. The tree exists so that one transaction can be proved to belong to a block without sending the others.

Each level hashes pairs of nodes from the level below, until one node remains.

A node without a partner moves up a level unchanged, and is not paired with itself, because pairing it would give the same root to a list with a repeated last element. Leaves and inner nodes are hashed with different prefixes, so that an inner node cannot be presented as a leaf.

The block hash covers the Merkle root of its transactions instead of each transaction hash. A miner computes the root once per candidate.

A proof lists the sibling of each node on the path from a leaf to the root, with its side. Verification rebuilds the path, and its length grows with the logarithm of the number of transactions.

## Headers

`BlockHeader` holds a block without its transactions, replaced by their root. A header can be checked on its own: its hash, its proof of work and the signature of its author.

## Payment proofs

`create_payment_proof` answers with the headers of the chain and, if the transaction is on it, the block index and its Merkle proof. `verify_payment` starts from the genesis hash the client already trusts, checks that every header is valid and linked to the previous one, and verifies the proof against the root of the indicated header. The number of confirmations is the distance from the tip.

The client trusts the headers of the peer that answers: it cannot check the transactions, so it relies on the work behind them.

The protocol `/rustchain/payment-proof/1` carries the request and the answer. The console command `verify <transaction hash>` asks a connected peer and checks the answer with `verify_payment`, without looking at the local chain beyond its genesis block.
