# Validation

A node treats everything it receives as untrusted, because it can come from any client. These are the rules applied to transactions and blocks.

## Transactions

Every input must spend an existing, unspent output. The public key in the input must be the recipient of that output, and the signature must match that key. The same check applies to the transactions of a received block.

The outputs of a transaction cannot exceed its inputs, and the mempool applies this rule on arrival, so that a block built from the mempool cannot be refused for it.

Input and output totals use checked additions. A total that does not fit in a `u64` makes the transaction invalid.

The hash of a transaction is recomputed from its content and must match the declared one.

The signature of an input covers the outputs of the transaction, so that changing where the funds go invalidates it.

## Blocks

The hash of a block is recomputed, and its signature must match the declared author.

A node running Proof of Authority applies the engine's `verify_block` to every block except the genesis block, including those obtained during synchronization.

A block ahead of the chain only needs to be well formed to be kept as pending. The rules that depend on the chain are applied when it can be attached.

Outside the genesis block, a coinbase must be the first transaction, must name the height of its block, and cannot pay more than the fees of the block plus the block reward, which is zero unless the engine sets it.
