---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 8

Consensus

---

## Consensus

The blockchain described so far involves a single node, which collects transactions in the mempool and organizes them into blocks to add to the chain.

In a network of multiple nodes, each node maintains its own mempool and a copy of the blockchain. Choosing the blocks to add therefore requires rules shared among the nodes.

---

## Consensus

Two nodes can simultaneously produce two blocks at the same height, for example 100, containing different transactions.

Even if both blocks are well formed, the nodes must apply rules to establish which one to include in their copy of the blockchain. These rules must allow the nodes to agree on the choice without depending on a central authority.

---

## Consensus

A **consensus algorithm** is the set of rules that allows the nodes of a distributed network to agree on a single shared state.

In a blockchain, the consensus rules define:

- The right to produce the next block;
- The moment at which the block can be produced;
- The checks with which the other nodes can ascertain the producer's right;
- The criterion for choosing the chain when multiple versions exist.

---

## Consensus

The operation of the algorithm must take into account the conditions under which the nodes communicate and participate in the network:

- Messages can arrive late, out of order, or not at all;
- Nodes can shut down or restart at any moment;
- The clocks of the nodes are not synchronized;
- Some nodes can deliberately misbehave.

---

## Byzantine faults

The shutdown of a node is a **crash fault**, in which the node stops participating in the network without sending false information.

A **Byzantine fault** occurs when a node sends false information, communicates different messages to different peers, or deliberately violates the rules of the protocol. The term derives from the _Byzantine Generals Problem_, described by Lamport, Shostak, and Pease in 1982.

A public blockchain must be able to operate even in the presence of hostile participants.

---

## Safety and liveness

A consensus algorithm must satisfy two types of properties:

- **Safety**: two honest nodes must not consider two different blocks at the same height as final;
- **Liveness**: the chain must continue to advance and transactions must be included.

In the presence of a network partition, in which groups of nodes cannot communicate with one another, it may be necessary to temporarily give up one of the two properties. The choice depends on the consensus algorithm used.

---

## Identity of participants

In an open network, an attacker can create a large number of nodes. A system that assigns one vote to each node would therefore allow the attacker to control the vote through a _Sybil_ attack, in which a single entity creates multiple false identities.

Participation in consensus must therefore be tied to a resource that the attacker cannot easily multiply.

---

## The main families

| Algorithm              | The scarce resource    | Examples                       |
| ---------------------- | ---------------------- | ------------------------------ |
| **Proof of Work**      | Computing power        | Bitcoin                        |
| **Proof of Stake**     | Locked capital         | Ethereum (since 2022), Cardano |
| **Proof of Authority** | Recognized identity    | Private networks, testnets     |
| **Classical BFT**      | Known membership       | PBFT, Tendermint               |

Classical BFT protocols require multiple rounds of voting among validators and tolerate up to `f` Byzantine nodes out of `3f + 1`.

---

## Finality

**Finality** indicates when a block can be considered irreversible.

- In Proof of Work it is **probabilistic**: each block added on top of a transaction makes its reversal less likely;
- In BFT protocols it is **deterministic**: once the quorum is reached, the block is final.

---

## From theory to implementation

Creating a block involves selecting the transactions, building the block, resolving consensus, adding it to the chain, and propagating it to the other nodes.

The code that carries out these phases is built starting from a **dummy algorithm**: having no rules on who can produce blocks, it makes it possible to focus on the operations common to any consensus algorithm.

---

## The dummy algorithm

The dummy algorithm follows only two rules:

- The node produces a block at regular time intervals, regardless of the content of the mempool;
- The block is signed with a key pair generated when the node starts.

An algorithm of this type cannot work in a network of multiple nodes, but it requires all the operations and data structures needed by real algorithms.

---

## The content and linking of blocks

A block groups transactions and must occupy a precise position within the chain. The code represents these two concepts through the `Transaction` and `Hash` types:

- `Transaction` is the unit of content of a block: transactions are the state changes whose order the network must establish;
- `Hash` is the cryptographic fingerprint of a piece of data: each block carries the hash of the previous block, and this reference determines the order of the blocks in the chain.

---

## The identity of the producer

A node must be able to ascertain who produced a block, without relying on what is declared by the node that sent it. Recognizing the producer requires public-key cryptography:

- `PublicKey` identifies the producer within the block, and can be known to all nodes;
- `PrivateKey` makes it possible to sign blocks, and must remain secret;
- `KeyPair` groups the two keys of a node, which are used together;
- `Signature` allows anyone who knows the public key to check the signature of the block.

---

## The cryptographic algorithm

Keys and signatures can be implemented with different algorithms, the choice of which is a design decision of the blockchain.

The `ActiveCryptoBackend` type represents the algorithm chosen at compile time, and provides the operations for key generation, signing, and verification. The consensus code uses this type, and therefore does not depend on the algorithm in use.

---

## The block

A block contains the data that links it to the chain and the transactions included:

```rust
pub struct Block {
    pub index: u32,
    pub hash: Hash,
    pub previous_block_hash: Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction>,
    pub author: PublicKey,
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

The `index` field represents the height of the block. The `author` and `signature` fields identify the node that produced it, while `metadata` contains the information specific to the consensus algorithm.

---

## The block

A block is created through the `Block::new` method:

```rust
pub fn new(
    index: u32,
    previous_block_hash: Hash,
    transactions: Vec<Transaction>,
    metadata: BlockMetadata,
    author: &PublicKey,
    private_key: &PrivateKey,
) -> Self
```

The method acquires the current timestamp, computes the hash of the block, and signs it with the author's private key.

The `BlockMetadata` enum provides one variant for each consensus algorithm. The dummy algorithm uses the `BlockMetadata::None` variant.

---

## The mempool

A mempool entry contains a copy of the transaction, the fee paid, and the timestamp of receipt:

```rust
pub struct MempoolEntry {
    pub tx: Transaction,
    pub fee: u64,
    pub timestamp: u128,
}
```

The `get_pending_entries` method of the `Mempool` struct returns the pending entries, sorted by descending fee.

---

## The blockchain

The `Blockchain` struct contains the chain and the mempool of the node. Consensus interacts with it through the following methods:

| Method              | Use in consensus                                  |
| ------------------- | ------------------------------------------------- |
| `get_mempool`       | Provides the candidate transactions for the block |
| `current_index`     | Allows the new block's height to be computed      |
| `get_current_block` | Provides the hash to link the new block to        |
| `is_initialized`    | Indicates whether there is a block to link to     |
| `add_block`         | Records the produced block in the chain           |

---

## The operations of consensus

A consensus algorithm must carry out the following operations:

- Select the transactions to include in the block;
- Build the block;
- Verify that the block complies with the rules of the algorithm;
- Establish when the node can produce a block;
- Wait between one check and the next.

Each algorithm carries out these operations differently, but the node must be able to invoke them without knowing the algorithm in use. In Rust, this contract is expressed through a trait.

---

## The `ConsensusAlgorithm` trait

The trait is defined within a new `consensus` module, and will be completed one operation at a time:

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    // ...
}
```

The `Send + 'static` bound makes it possible to transfer the algorithm into a dedicated thread: `Send` indicates that the value can be moved between threads, while `'static` indicates that it contains no references to data with a limited lifetime.

The implementation of the dummy algorithm is named `DummyConsensus`, and is built alongside the trait.

---

## Transaction selection

The criterion for selecting transactions is at the discretion of the node and does not depend on the consensus algorithm. The trait can therefore provide a default implementation, which takes the entries sorted by fee up to a maximum of `MAX_TRANSACTIONS_PER_BLOCK`:

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    fn select_mempool_entries_for_block(&self, mempool: &Mempool) -> Vec<MempoolEntry> {
        let mut entries = mempool.get_pending_entries();

        entries.truncate(MAX_TRANSACTIONS_PER_BLOCK);

        entries
    }
}
```

The default implementation can be overridden by algorithms that require a different selection criterion.

---

## Building the block

Building the block takes the height, the hash of the previous block, and the selected transactions. The operation can fail, and each algorithm defines its own errors through an associated type:

```rust
pub trait ConsensusAlgorithmError {}

pub trait ConsensusAlgorithm: Send + 'static {
    type Error: ConsensusAlgorithmError;

    fn create_block(
        &self,
        index: u32,
        previous_block_hash: Hash,
        mempool_entries: Vec<MempoolEntry>,
    ) -> Result<Block, Self::Error>;
}
```

---

## The `DummyConsensus` struct

The dummy algorithm stores the key pair with which it signs blocks, generated when the struct is created:

```rust
pub struct DummyConsensusError;
impl ConsensusAlgorithmError for DummyConsensusError {}

pub struct DummyConsensus {
    author: KeyPair,
}

impl DummyConsensus {
    pub fn new() -> Self {
        Self {
            author: ActiveCryptoBackend::generate_keypair(),
        }
    }
}
```

---

## Building the block

The dummy algorithm collects the transactions from the selected entries and creates the block:

```rust
fn create_block(
    &self,
    index: u32,
    previous_block_hash: Hash,
    mempool_entries: Vec<MempoolEntry>,
) -> Result<Block, Self::Error> {
    let transactions = mempool_entries.into_iter().map(|entry| entry.tx).collect();

    Ok(Block::new(
        index,
        previous_block_hash,
        transactions,
        BlockMetadata::None,
        &self.author.public_key,
        &self.author.private_key,
    ))
}
```

---

## Verifying the block

Each consensus algorithm defines the rules that a block must comply with:

```rust
fn verify_block(&self, block: &Block) -> bool;
```

The dummy algorithm introduces no rules of its own, and merely calls the `is_valid` method of the block:

```rust
fn verify_block(&self, block: &Block) -> bool {
    block.is_valid()
}
```

---

## The decision to produce a block

The decision to produce a block is the operation that most distinguishes one consensus algorithm from the others:

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool;
```

The dummy algorithm produces a block at every check, provided that the chain contains at least the genesis block, to which the new block can be linked:

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
    blockchain.is_initialized()
}
```

---

## Waiting

Between one check and the next, the node must suspend execution, so as not to occupy the CPU needlessly:

```rust
fn wait(&mut self);
```

In the dummy algorithm, the wait serves as a timer: the duration, added as a parameter of `DummyConsensus::new` and stored in the `step_duration` field, determines the interval between one block and the next:

```rust
fn wait(&mut self) {
    sleep(self.step_duration);
}
```

---

## Exercise

- Create the `consensus` module and define the `ConsensusAlgorithm` trait, with the default method `select_mempool_entries_for_block`;
- Implement the trait for the `DummyConsensus` struct;
- Write a test that invokes `create_block` and verifies that the resulting block contains the transactions received.

---

## The production cycle

The production cycle of a block involves a sequence of operations that is common to the algorithms:

1. Decide whether it is time to produce a block;
2. Select the transactions;
3. Build the block;
4. Verify the resulting block;
5. Add it to the chain.

The condition that determines whether the node can produce a block depends on the consensus algorithm used. The sequence can therefore be defined only once within the trait.

---

## The production cycle

```rust
pub trait ConsensusAlgorithm: Send + 'static {
    // ...

    fn step(&mut self, blockchain: &mut Blockchain) {
        if self.should_produce_block(blockchain) {
            self.produce_block(blockchain);
        }
    }
}
```

The `step` method calls `produce_block` when `should_produce_block` returns `true`. Each algorithm defines the production conditions, the methods for building and verifying the block, and the duration of the wait.

---

## The production cycle

```rust
fn produce_block(&self, blockchain: &mut Blockchain) {
    let entries = self.select_mempool_entries_for_block(blockchain.get_mempool());

    let block = self.create_block(
        blockchain.current_index() + 1,
        blockchain.get_current_block().hash,
        entries,
    );

    let Ok(block) = block else {
        error!("Unable to produce block!");
        return;
    };

    if !self.verify_block(&block) {
        error!("Produced block {} is invalid", block.print_hash());
        return;
    }

    blockchain.add_block(block);
}
```

---

## The consensus thread

The production cycle must be repeated for the entire lifetime of the node, without blocking its other activities. The `Consensus` struct runs it within a dedicated thread and controls its start and stop:

```rust
pub struct Consensus {
    thread_handler: Option<JoinHandle<()>>,
    is_running_flag: Arc<AtomicBool>,
}
```

`AtomicBool` is a boolean that can be read and modified by multiple threads without using a `Mutex`. The thread checks its value at every iteration and terminates when the value becomes `false`.

---

## The consensus thread

```rust
pub fn start_consensus(
    &mut self,
    consensus_algorithm: impl ConsensusAlgorithm,
    blockchain: Arc<Mutex<Blockchain>>,
) {
    let blockchain_local = Arc::clone(&blockchain);
    let is_running_flag_local = Arc::clone(&self.is_running_flag);

    self.is_running_flag.store(true, Ordering::Release);

    let handler = thread::spawn(move || {
        let mut consensus_algorithm = consensus_algorithm;
        while is_running_flag_local.load(Ordering::Acquire) {
            {
                let mut blockchain = blockchain_local.lock().unwrap();

                consensus_algorithm.step(&mut blockchain);
            }

            consensus_algorithm.wait();
        }
    });

    self.thread_handler = Some(handler);
}
```

---

## The consensus thread

The flag must be set before the thread is created: otherwise, the thread could read the value `false` and terminate immediately.

The `Ordering::Release` and `Ordering::Acquire` parameters guarantee that the value written by one thread is visible to the thread that reads it.

To stop consensus, the `stop_consensus` method sets the flag to `false` and waits for the thread to terminate through `join`.

---

## The consensus thread

The `step` method runs while the thread holds the lock on the blockchain. The call to `wait` occurs after the lock is released:

```rust
{
    let mut blockchain = blockchain_local.lock().unwrap();

    consensus_algorithm.step(&mut blockchain);
}

consensus_algorithm.wait();
```

The wait must be performed outside `step`, to allow other threads to access the blockchain during that interval.

---

## Exercise

- Add to the trait the `produce_block` method and the default implementation of `step`;
- Create the `Consensus` struct, with the `start_consensus` and `stop_consensus` methods;
- Write a test that starts `DummyConsensus` on a blockchain with a genesis block and verifies that a transaction added to the mempool is included in a new block.

---

## The limits of the dummy algorithm

The dummy algorithm carries out all the operations of consensus, but does not answer the questions that a real algorithm must resolve: it does not establish which nodes have the right to produce a block, nor at what moment.

In a network of multiple nodes, each would produce its own blocks when its own timer expired, and the nodes would have no criterion for agreeing on a single chain.

---

## Open questions

The node has a block production cycle that is independent of the algorithm used. The following remain to be addressed:

- The creation of an executable program that starts the node;
- A node identity that stays the same from one startup to the next;
- A consensus algorithm in which the right to produce blocks is regulated.
