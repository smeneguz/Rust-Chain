# Consensus

A consensus engine implements the `ConsensusAlgorithm` trait, so that the node can use it without knowing which algorithm is in use.

## Transaction selection

Engines select block contents through the default `select_mempool_entries_for_block`: pending entries by descending fee, up to `MAX_TRANSACTIONS_PER_BLOCK`. An engine overrides the method only to use a different policy.

## Dummy consensus

`DummyConsensus` has no rule about who may produce blocks. It signs with the key pair it receives and is used to exercise the operations shared by every engine.

It produces a block at every check once the chain is initialized, so `wait` acts as the timer between blocks. Blocks may be empty.

## Production cycle

`step` asks the engine `should_produce_block` and, on a positive answer, runs the shared `produce_block`: select transactions, `create_block`, `verify_block`, `add_block`.

`verify_block` is applied to blocks the engine has just produced. Received blocks go through the same rules when the node registers the engine with `Blockchain::set_block_verifier`, which the genesis block is exempt from.

## Consensus thread

`Consensus` runs the cycle in a dedicated thread. `step` runs with the blockchain locked; the lock is released before `wait`. The running flag is set before the thread is spawned, so the thread cannot read a stale `false` and exit at once.

## Proof of Authority

Only the validators in the authorized set may produce blocks. The set is kept sorted by the bytes of each public key, so two nodes that know the same validators hold them in the same order, whatever order they learned them in.

The validator expected at a given height is `signers[block_index % signers.len()]`. The function depends only on the height and on the validator set, so every node computes the same answer without communicating.

A validator builds blocks with its local key and `BlockMetadata::PoA`. `verify_block` checks that the author is an authorized validator, that it is the expected validator for that height and that the signature matches.

A validator produces when three conditions hold: it has a local signing key, it is the expected validator for the next height, and at least `block_time` has passed since the timestamp of the last block. `wait` polls ten times per `block_time`. Blocks are produced even when the mempool is empty.

The validator is paid with the fees of the transactions in its block, collected in a coinbase transaction placed first and built with `Transaction::coinbase`, whose hash includes the block index so that two coinbases with the same outputs stay distinct. A block whose transactions pay no fee has no coinbase. The engine mints nothing beyond the fees, so the amount in circulation is the one allocated by the genesis block.

## Proof of Work

A miner searches for a nonce such that the block hash starts with at least `difficulty` zero bits. Finding it takes many attempts on average, while checking it takes one hash. The difficulty and the nonce are part of the hashed metadata, and the block is signed only after the nonce has been found.

`verify_block` checks that the block is well formed and that its hash satisfies the difficulty it declares.

`Consensus` holds the chain lock for the whole of a `step`, so `ProofOfWork::step` tries a limited number of nonces and keeps the candidate between steps. The console and the network can use the chain in between. A candidate built on a block that is no longer the tip is discarded.

A miner is paid a fixed `block_reward` plus the fees of its block, in a coinbase that every block carries.

Every `adjustment_interval` blocks the difficulty is recomputed from the timestamps of the last window, skipping the first window, which would be measured from the genesis timestamp. One bit more if the window took less than half of the target, one bit less if it took more than twice, with a minimum of one. Every node computes the same value from the chain.

`verify_block_in_chain` checks that the declared difficulty is the expected one, and that the timestamp is not older than the previous block nor more than `MAX_FUTURE_DRIFT_MS` in the future, because timestamps are what the adjustment relies on.

The work of a block is `2^difficulty`, the number of attempts expected to find it. Blocks of the other engines have no work.

A node follows the chain with the most accumulated work. A competing block is kept aside and, when its branch holds strictly more work than the main chain above their common ancestor, the node reorganizes: it detaches the blocks above the ancestor, undoes their effects and attaches the branch, validating each block against the state it finds. If a block is refused, the original chain is restored. Transactions of the abandoned blocks return to the mempool when still valid.

With equal work the node stays on the chain it already has. Blocks without work never compete, so a Proof of Authority chain does not reorganize.
