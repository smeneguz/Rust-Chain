# Ledger

## Local study setup (2026-11-12)

### Study materials and reproducible environment

- **What:** added an Italian entry point, a map of all 20 sessions to slides and historical commits, study notes, a progress checklist, isolated exercise worktrees and local PoA/PoW lab preparation. Rust 1.88.0 is selected per repository; the supplied lockfile is unchanged.
- **Why / evidence:** the course bundle includes all materials and 74 commits but no README. The machine's default Rust 1.85 cannot compile the locked libp2p dependencies. The toolchain file also installs `rustfmt` and `clippy`, so lint runs on the same compiler.
- **Outcome:** the original course history is unchanged up to `c8eb75e`; study additions are separate commits on top of it. Generated identities and chain data stay in the ignored `.studio/` directory. `cargo fmt --check` passes; `cargo clippy` reports only style warnings in the original course code, left as is so that the code matches the slides.

### Fresh source ports for peer connections

- **What:** outgoing peer connections now use `DialOpts::allocate_new_port` instead of the default best-effort reuse of the listening port.
- **Why / evidence:** the real-process laboratory reproduced a node restoring its balance after a restart but failing to reconnect and resume the two-validator chain. The failure is intermittent: on 2026-12-16, without the change, 2 of 6 runs of `scripts/verifica_laboratorio.py` timed out waiting for the chain to resume; with the change, 0 of 6 failed. Waiting two seconds before restarting did not resolve it. libp2p's default dial options reuse an existing port when possible; requesting a fresh source port avoids that reuse during reconnection. The sample is small, so this supports the cause rather than proving it.
- **Validation:** `scripts/verifica_laboratorio.py` checks a transfer, a payment proof from the peer, balance restoration and resumed block production after an immediate restart. It also waits for the first listener before starting the second node, because the original network only dials configured peers at startup.
- **Outcome:** the real-process check passes with fresh source ports, and all 142 workspace tests still pass on macOS arm64 with Rust 1.88.0. The session 5 initial worktree also compiles. Other historical snapshots and the alternative cryptographic feature sets were not individually tested during this setup.

## Repository

### History organized by topic

- **What:** rebuilt the commits that precede the consensus sessions as a sequence by topic: cryptography, transactions, blocks, chain, unspent outputs, mempool. The sample `config/` directory, which held a private key, is gone from every commit.
- **Why / evidence:** the code is handed to students step by step, and the earlier history was a record of the development, with drafts of later topics.
- **Outcome:** the resulting code is identical to the previous one. The original history is kept in the local tag `history-original`, without the private key.

## Node

### Binary package

- **What:** created the `rustchain` binary with the `generate-keypair` command. The earlier binary draft and its sample `config/` directory were removed together with the consensus drafts.
- **Why / evidence:** students meet the binary for the first time in the node session, and the history should introduce each part when the course reaches it.
- **Outcome:** the binary is rebuilt step by step in the following commits.

### Node identity generation

- **What:** added `create-config`, which generates a key pair and writes it in `config.json`.
- **Why / evidence:** consensus rules that grant rights to nodes need identities that are known before the node starts.
- **Outcome:** each configuration directory holds a stable identity.

### Node identity loading

- **What:** `Config` reads `node_identity` and converts it into a `KeyPair`.
- **Why / evidence:** the identity written by `create-config` was never read.
- **Outcome:** a test loads the identity written by `create-config` and signs with it.

### Dummy engine signs with the node identity

- **What:** `DummyConsensus::new` receives the key pair instead of generating one.
- **Why / evidence:** the author of the blocks changed at every restart.
- **Outcome:** the author of the blocks is the identity of the node.

### Deterministic genesis

- **What:** added `Block::genesis` and the `Genesis` configuration.
- **Why / evidence:** `Block::new` reads the clock, so two nodes would build different first blocks and never share a chain.
- **Outcome:** a test builds the block twice from the same file and gets the same hash.

### Run command

- **What:** added `rustchain run`.
- **Why / evidence:** a node needs a single entry point that joins identity, genesis and consensus.
- **Outcome:** a node starts from a configuration directory and produces blocks.

### Validators in the genesis file

- **What:** the genesis file can select Proof of Authority and list its validators, and `run` starts that engine.
- **Why / evidence:** every node must know the same validators before the chain starts.
- **Outcome:** a node listed as a validator produces blocks from its configuration directory.

### Balance of a public key

- **What:** added `UtxoSet::unspent_for` and `Blockchain::get_balance`.
- **Why / evidence:** the UTXO model stores no balances, so a balance is the sum of the unspent outputs of a key. Sending funds needs the same list.
- **Outcome:** a test checks the balances before and after a block that spends an output.

### Transfers

- **What:** added `Blockchain::create_transfer`, which selects unspent outputs of the sender, signs them and adds a change output.
- **Why / evidence:** an output is spent whole, so the excess has to go back to the sender. The fee is whatever the outputs leave uncovered.
- **Outcome:** tests cover a transfer with change, one without, and a sender without enough funds.

### Node console

- **What:** `rustchain run` reads commands from standard input through `console::execute`, starting with `balance`.
- **Why / evidence:** nodes do not talk to each other yet, so the terminal is the only way to reach a running node. The main thread was idle and the chain was already behind a mutex.
- **Outcome:** tests call `execute` directly, without starting a node. A line that cannot be read is reported and the console keeps reading.

### Transfers from the console

- **What:** added the `send` console command, which calls `Blockchain::create_transfer` and `Blockchain::add_transaction`.
- **Why / evidence:** blocks need transactions, and until now no running node could receive one.
- **Outcome:** the mempool fills from the terminal and the next block includes the transfer.

### Conflicting transactions in the mempool

- **What:** `Blockchain::add_transaction` rejects a transaction with an input already used by a pending transaction, through `Mempool::is_output_reserved`.
- **Why / evidence:** an output stays unspent until a block consumes it, so two transfers sent within one block time both passed `check_transaction`. The block holding both was invalid, the entries stayed in the mempool and every later block failed the same way, halting the chain. Resubmitting a transaction had the same effect, because the receive timestamp is part of the `MempoolEntry` identity. The check is outside `check_transaction`, which also runs on the entries already pending and would make each one conflict with itself.
- **Outcome:** the first transaction received wins and the chain keeps advancing. Lifted from the deliberate flaws kept for the course, together with an explanation in the slides.

## Storage

### Block store

- **What:** added `BlockStore`, which appends each block as one JSON line and reads the file back.
- **Why / evidence:** blocks are the only state that cannot be rebuilt: balances derive from them, and the mempool is transient. One line per block allows appending without rewriting the file. `sync_data` forces the write to disk before the block is considered stored.
- **Outcome:** a test reads back two blocks from a reopened file.

### Chain restored at startup

- **What:** `Blockchain::restore_from` applies the stored blocks and then starts appending new ones. `rustchain run` calls it after creating the chain from the genesis block.
- **Why / evidence:** a restarted node used to lose its whole chain. Replaying through `add_block` rebuilds the unspent outputs without storing them separately, so they can never disagree with the blocks.
- **Outcome:** tests restart a chain from its file, check that blocks are not stored twice, and refuse an altered file.

### Interrupted writes

- **What:** `BlockStore::read_blocks` discards a final line that has no newline.
- **Why / evidence:** a node can be stopped halfway through a write. The newline is written last, so a line without it was never considered stored, and keeping it would block every later restart.
- **Outcome:** a test appends half a block to the file, restarts, and keeps adding blocks.

### Missing blocks in the store

- **What:** `Blockchain::restore_from` checks that each stored block reaches the height it declares.
- **Why / evidence:** `add_block` returns `true` for a block it only keeps as pending, so a file with a line removed restored a shorter chain without any error, and a transfer disappeared.
- **Outcome:** a test removes a line and finds the restore refused.

## Network

### Network draft removed

- **What:** removed the `network` module (TCP client and server, empty `peer` and `swarm`), the `tokio` and `serde_json` dependencies of `chaincore`, which nothing else used, and the commented-out `libp2p` dependency.
- **Why / evidence:** students have only seen Tokio and libp2p in standalone projects, never the network layer of this project, and the history should introduce each part when the course reaches it.
- **Outcome:** the draft remains in the local tag `history-original`, and the `network` branch keeps the Noise backend draft. The network layer is rebuilt when the course reaches it.

### Transaction wire format

- **What:** `Transaction`, `TransactionInput` and `TransactionOutput` derive `Serialize` and `Deserialize`, with hex helpers for hashes, keys and signatures. `CryptoSignature` gained `from_bytes`.
- **Why / evidence:** nodes must exchange transactions, and JSON with hex strings can be read in a terminal and reproduced by each student's client.
- **Outcome:** round trip tests pass on all three cryptographic backends.

### Block wire format

- **What:** `Block` and `BlockMetadata` derive `Serialize` and `Deserialize`.
- **Why / evidence:** the block hash covers fields encoded as bytes, so it does not depend on how the JSON is formatted.
- **Outcome:** a decoded block equals the original and still passes `is_valid`.

### libp2p node

- **What:** added the `network` module with a libp2p swarm over TCP, Noise and Yamux, started by `rustchain run` from the `host`, `port` and `nodes` configuration fields. `nodes` now holds multiaddresses and is empty by default.
- **Why / evidence:** Tokio runs in its own thread so that the blocking consensus thread and console stay as they are.
- **Outcome:** a test connects two swarms on the loopback interface.

### Transaction propagation

- **What:** the node subscribes to a gossipsub topic for transactions, publishes new mempool entries and adds the transactions it receives to its mempool.
- **Why / evidence:** reading the mempool on a timer leaves the console and `Blockchain` unaware of the network.
- **Outcome:** a test sends a transfer on one node and finds it in the mempool of a peer.

### Block propagation

- **What:** the node publishes the blocks whose author is its own identity and adds the blocks it receives to the chain.
- **Why / evidence:** gossipsub already forwards messages through the mesh, so a node only has to publish what it created. Filtering by author also prevents announcing again the blocks obtained from others.
- **Outcome:** a test produces a block on one node and finds it on a peer.

### Chain synchronization

- **What:** added a request-response protocol that returns the blocks from a given height, used on connection and when a gossiped block is ahead of the local chain.
- **Why / evidence:** gossip only carries blocks to the nodes connected at that moment, so a node that joins later has to ask for the past.
- **Outcome:** a test connects a node with only the genesis block to a peer with three more blocks and finds them on the new node.

### Production held back until the first synchronization

- **What:** `start_network` returns a channel that signals the first complete synchronization, and `rustchain run` waits on it for up to `INITIAL_SYNC_TIMEOUT` before starting the consensus.
- **Why / evidence:** a node without a stored chain begins at the genesis block, whose timestamp makes the block time already elapsed. Reproduced with two validators on real processes, restarting one after deleting its file: the validator holding the turn for height 1 produced a new block 1 before the synchronization answered, rejected the existing chain with an invalid parent and stayed at height 1, while the other stopped at height 8 waiting for its turn. With round robin turns there is one legitimate producer per height, so this was a startup defect and not a matter of choosing between chains.
- **Outcome:** the restarted validator catches up and the chain continues. The timeout keeps validators started together from waiting for each other.

## Consensus

### Running flag set before the production thread starts

- **What:** `Consensus::start_consensus` now sets `is_running_flag` before spawning the production thread.
- **Why / evidence:** the flag was set after the spawn, so the thread could read `false` and exit at once while `is_running()` reported `true`. A stress test saw it in 9 of 20000 starts.
- **Outcome:** 0 of 20000 starts with the same stress test.

### Consensus drafts removed

- **What:** removed the `consensus` module (dummy, Proof of Authority and Proof of Work drafts), the metadata payload trait and the consensus variants of `BlockMetadata`.
- **Why / evidence:** students meet consensus for the first time in session 9, and the history should introduce each part when the course reaches it.
- **Outcome:** the drafts remain in the local tag `history-original`. The consensus code is rebuilt step by step in the following commits.

### Consensus trait and transaction selection

- **What:** added the `ConsensusAlgorithm` trait with a default transaction selection.
- **Why / evidence:** selection is at the discretion of the node and does not depend on the algorithm.
- **Outcome:** first building block of the consensus module.

### Block construction and dummy engine

- **What:** added `create_block` and an associated error type to the trait, and the `DummyConsensus` engine.
- **Why / evidence:** a rule-free engine lets the shared operations be built before any real algorithm.
- **Outcome:** blocks are built with `BlockMetadata::None` and signed with a generated key pair.

### Block verification

- **What:** added `verify_block` to the trait. `DummyConsensus` delegates to `Block::is_valid`.
- **Why / evidence:** each engine defines the rules a block must respect, and the dummy engine has none of its own.
- **Outcome:** blocks built by the engine pass its verification.

### Production decision and wait

- **What:** added `should_produce_block` and `wait` to the trait. `DummyConsensus` produces at every check once the chain is initialized, and `wait` sleeps for a configured duration.
- **Why / evidence:** the decision to produce is what most distinguishes one algorithm from another. A timer keeps the dummy engine producing at a regular pace instead of reacting to the mempool.
- **Outcome:** the trait now covers every operation an engine must define.

### Shared production cycle

- **What:** added `produce_block` and `step` as default methods of the trait.
- **Why / evidence:** the sequence is the same for every engine; only the decision to produce differs.
- **Outcome:** an engine defines only what makes it different.

### Consensus thread

- **What:** added `Consensus`, which runs an engine in a dedicated thread with `start_consensus` and `stop_consensus`.
- **Why / evidence:** the cycle must repeat for the lifetime of the node without blocking its other activities.
- **Outcome:** a test runs the dummy engine in its thread and sees a pending transaction confirmed.

### Ordered validator set

- **What:** added `ProofOfAuthority` with validators in a `Vec` sorted by public key bytes.
- **Why / evidence:** `HashSet` iteration order is random per instance, and turn assignment needs an order every node agrees on.
- **Outcome:** the order depends only on which validators are present.

### Turn assignment by height

- **What:** added `ProofOfAuthority::expected_signer`, a round robin over the sorted validators keyed by block index.
- **Why / evidence:** the height is known to every node and needs no synchronised clock.
- **Outcome:** the turn is a pure function, tested without running the engine.

### Timed Proof of Authority engine

- **What:** implemented `ConsensusAlgorithm` for `ProofOfAuthority`, with a local signer, `block_time` and the `BlockMetadata::PoA` variant.
- **Why / evidence:** the timer is anchored to the previous block so all validators measure from the same instant. Empty blocks keep the chain advancing and the rotation observable.
- **Outcome:** a test runs two validators on one shared chain and checks that every block comes from the expected author.

### Fee-only rewards in Proof of Authority

- **What:** `ProofOfAuthority::create_block` adds a coinbase transaction paying the sum of the fees to the signer.
- **Why / evidence:** a validator has no mining cost to recover, so minting new funds is not needed and the supply stays as defined by the genesis block. Blocks without fees carry no coinbase, to avoid outputs of amount zero.
- **Outcome:** a test checks the balances of sender, recipient and validator after a produced block.

### Distinct coinbase transactions

- **What:** added `Transaction::coinbase` and the `coinbase_block_index` field, included in the hash, and used them for the Proof of Authority reward.
- **Why / evidence:** a coinbase has no inputs, so its hash depended only on its outputs. Two blocks by the same validator with the same total fee produced the same hash and the same UTXO reference, and `UtxoSet::add_utxo` dropped the second payment: on a running node the balance reached 935 instead of 940.
- **Outcome:** a test pays one validator twice with the same fee and finds both payments. Lifted from the deliberate flaws kept for the course, together with an explanation in the slides. The block index in a coinbase is not validated against the block, like the other coinbase checks kept for the course.

## Validation

### Ownership of the spent outputs

- **What:** `Blockchain::has_authorized_inputs` checks that the key in each input owns the output and that the signature is valid, for mempool transactions and for blocks.
- **Why / evidence:** nothing compared the input key with the output recipient or verified the signature, so any client could spend any output. Tests reproduced the theft before the check existed.
- **Outcome:** both forms of theft are rejected, in the mempool and in blocks.

### Overspending transactions in the mempool

- **What:** `Blockchain::add_transaction` rejects a transaction whose outputs exceed its inputs.
- **Why / evidence:** the check existed only for blocks. The transaction entered the mempool with fee zero, every block that included it was refused, and it stayed there, halting the chain.
- **Outcome:** the transaction no longer reaches the mempool.

### Overflow in transaction totals

- **What:** `Transaction::get_output_total` and `Totals::for_transaction` use checked additions and report an overflow as an error.
- **Why / evidence:** two large outputs wrapped around to a small total in release builds, creating funds from nothing, and panicked in debug builds, stopping the receiving node.
- **Outcome:** the transaction is rejected in both build profiles.

### Recomputed transaction hash

- **What:** `Transaction::is_valid` recomputes the hash, and `Blockchain::add_transaction` reports a refusal from the mempool.
- **Why / evidence:** the block hash covers the hashes of its transactions and not their content, so the outputs inside a valid block could be replaced without invalidating it. The refusal of `Mempool::add_entry` was also ignored.
- **Outcome:** an altered transaction is rejected, alone or inside a block.

### Signature over the outputs

- **What:** `TransactionInput` signs the referenced output, the public key and all the outputs of the transaction. `Transaction::transfer` builds the outputs first and then signs each input.
- **Why / evidence:** the signature covered only the referenced output, so a relaying node could replace the recipient and recompute the hash while the signature stayed valid.
- **Outcome:** a transaction with altered outputs is rejected.

### Block signature

- **What:** `Block::is_valid` verifies the signature against the author.
- **Why / evidence:** any client could publish a block naming someone else as its author.
- **Outcome:** a block signed with a different key is rejected.

### Consensus rules on received blocks

- **What:** `ProofOfAuthority::verify_block` checks the turn, and `Blockchain::set_block_verifier` applies the engine's rules in `validate_block`. `run` registers the verifier before starting the network.
- **Why / evidence:** the rules ran only on blocks the node produced itself, so any client could publish blocks without being a validator. The verifier is set before the network starts so that synchronized blocks are covered too.
- **Outcome:** blocks from unknown authors or out of turn are rejected.

### Future blocks that depend on missing ones

- **What:** `Blockchain::add_block` checks the rules that depend on the chain only when the block can be attached.
- **Why / evidence:** a block ahead of the chain was validated against the current outputs, so it was discarded if it spent an output created by a block not received yet.
- **Outcome:** the block stays pending and is attached when the missing block arrives.

### Coinbase rules

- **What:** `Blockchain::check_block_coinbase` checks position, height and amount of the coinbase.
- **Why / evidence:** a producer could pay itself any amount, so the supply was not bounded by the genesis block.
- **Outcome:** a coinbase above the fees, out of place or built for another height is rejected, and one equal to the fees is accepted.

## Proof of Work

### Proof of Work metadata

- **What:** added the `BlockMetadata::PoW` variant, with difficulty and nonce included in the block hash.
- **Why / evidence:** the proof must be bound to the block, so changing the nonce has to change the hash.
- **Outcome:** a test checks that two nonces produce different metadata hashes.

### Mining

- **What:** added `ProofOfWork`, which implements `ConsensusAlgorithm` by searching a nonce over a candidate block.
- **Why / evidence:** the difficulty is counted in leading zero bits, so each step doubles the expected work. The hash is computed per attempt and the signature only at the end, because signing is far more expensive than hashing.
- **Outcome:** tests mine a block at low difficulty and reject blocks without enough work.

### Mining in batches

- **What:** `ProofOfWork` overrides `step` to try `ATTEMPTS_PER_STEP` nonces and keep the candidate between steps.
- **Why / evidence:** mining inside `create_block` would hold the chain lock until a nonce is found, freezing the console and the network for the whole search. Working in batches also lets the miner notice a new tip, and stop when the node stops.
- **Outcome:** tests check the bounded step, the eventual block and the abandoned candidate.

### Block reward

- **What:** the miner receives `block_reward` plus the fees, and `Blockchain::set_block_reward` raises the coinbase limit accordingly.
- **Why / evidence:** in an open network mining has a real cost, and the reward pays for it and puts new funds into circulation. Proof of Authority keeps a reward of zero.
- **Outcome:** tests check the miner balance and the coinbase limit.

### Proof of Work from the genesis file

- **What:** the genesis file can select `pow`, and `run` starts the engine and registers its rules and its reward before the network starts.
- **Why / evidence:** every node must apply the same difficulty and reward from the first block.
- **Outcome:** a node mines blocks and earns the reward from its configuration directory.

### Difficulty adjustment

- **What:** `ProofOfWork::expected_difficulty` recomputes the difficulty every `adjustment_interval` blocks. `ConsensusAlgorithm::verify_block_in_chain` lets an engine check a block against the chain, and `BlockVerifier` receives the chain.
- **Why / evidence:** a fixed difficulty cannot follow the hash power of the network. The rule must be deterministic and checkable from the chain alone, otherwise a miner could declare an easier target. The timestamp limits stop a miner from lowering the difficulty with invented times.
- **Outcome:** tests cover the adjustment, the wrong difficulty and the far future timestamp.

## Forks

### Work of a block

- **What:** added `BlockMetadata::work` and `Block::has_required_work`.
- **Why / evidence:** two chains can only be compared by the effort spent on them, and the height says nothing about it once the difficulty varies.
- **Outcome:** a test checks that each difficulty bit doubles the work.

### Undoing a block

- **What:** added `UtxoSet::revert_block`, which removes the outputs a block created and marks as unspent those it consumed.
- **Why / evidence:** leaving a chain means taking back its effects. Transactions are undone in reverse order because a later one can only depend on an earlier one.
- **Outcome:** a test applies a block and reverts it.

### Competing blocks

- **What:** `Blockchain::add_block` keeps blocks with work whose parent is known but is not the tip, up to `MAX_SIDE_BLOCKS`, after checking their proof.
- **Why / evidence:** discarding a block at an occupied height made every fork permanent. The proof is checked before storing so that keeping a side block costs the sender real work.
- **Outcome:** tests keep a competing block and refuse one without its work.

### Fork choice

- **What:** `Blockchain::try_reorganize` compares the work of a branch with the main chain above their common ancestor, and `reorganize` switches to it, restoring the original chain if a block of the branch is refused.
- **Why / evidence:** two miners stayed on different chains forever: on real processes 97 of 98 common heights differed. Comparing work rather than height stops a long chain of easy blocks from winning. Each block is validated only once its parent state is in place, because the expected difficulty depends on the branch.
- **Outcome:** tests cover the switch, a shorter chain with more work, the mempool, an invalid branch, a return to an abandoned branch, and Proof of Authority, which never competes.

### Storing a reorganized chain

- **What:** `BlockStore::rewrite` writes the chain to a temporary file and renames it over the store.
- **Why / evidence:** a reorganization replaces blocks in the middle of an append-only file. A rename is atomic, so a crash leaves either the old file or the new one, never a mix.
- **Outcome:** a test restarts from the file after a reorganization and finds the new tip.

### Synchronization across forks

- **What:** requests start `SYNC_OVERLAP` blocks below the tip, a gossiped block with an unknown parent triggers a request, and the announcement height follows a chain that became shorter.
- **Why / evidence:** asking only for the blocks above the local tip cannot connect two different chains. A reorganization can also lower the height, which would have silenced the announcements of new blocks. The overlap limits the depth of a fork that a node can recover from.
- **Outcome:** a test connects a node to a peer with a heavier chain and finds it adopted.

## Light client

### Merkle root

- **What:** added `merkle_root`, which reduces a list of hashes to one by hashing pairs level by level.
- **Why / evidence:** a full node gains nothing from a tree compared with hashing the list, because it reads every transaction anyway. The tree is needed only by a client that wants to check one transaction without the others.
- **Outcome:** tests check that the root depends on each leaf and on their order.

### Duplicated leaves and inner nodes

- **What:** a node without a partner moves up unchanged, and leaves and inner nodes use different hash prefixes.
- **Why / evidence:** pairing the last node with itself, as Bitcoin does (CVE-2012-2459), gave the same root to `[a, b, c]` and `[a, b, c, c]`. Without prefixes the root of two leaves equalled the root of a list holding that hash as its only leaf. Tests reproduced both before the change.
- **Outcome:** both lists now have different roots.

### Merkle root in the block hash

- **What:** `Block::create_hash` takes the root of the transactions, and `Candidate` computes it once.
- **Why / evidence:** the hash used to go through every transaction, once per mining attempt. This changes the hash of every block, so existing chains and `chain.jsonl` files stop being valid, which makes it an incompatible change of the rules.
- **Outcome:** a test checks that the block hash depends on the transactions.

### Inclusion proofs

- **What:** added `merkle_proof` and `verify_merkle_proof`.
- **Why / evidence:** this is the only capability the tree adds over hashing the list: with 256 transactions a proof holds 8 hashes instead of 256.
- **Outcome:** a test verifies every leaf of every list size from 1 to 33, covering the nodes that move up unchanged.

### Block headers

- **What:** added `BlockHeader`, `Block::header` and `Blockchain::get_headers`.
- **Why / evidence:** a client that does not download transactions needs something of fixed size to check, and the root in the header is what proofs are verified against.
- **Outcome:** tests check a valid header, an altered root and a wrong author.

### Payment proofs

- **What:** added `create_payment_proof` and `verify_payment`, which check a payment with headers and a proof only.
- **Why / evidence:** this is the use that justifies the tree. The check starts from the genesis hash because nothing else can be trusted by a client that does not validate transactions.
- **Outcome:** tests confirm a payment and reject a wrong transaction, another chain, a removed header and an altered genesis header, whose root was otherwise unchecked.

### Payment queries on the network

- **What:** added a request-response protocol for payment proofs and the `verify` console command, connected through a channel polled by the network loop.
- **Why / evidence:** the console and the consensus thread are blocking, so the query travels on a standard channel, like the announcements read on a timer.
- **Outcome:** a test confirms a payment made on one node by asking it from another.
