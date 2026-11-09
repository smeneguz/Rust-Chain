---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 10

Genesis and Proof of Authority

---

## The genesis block

Each block links to the previous one through its hash, except for the first. The **genesis block** is the starting point of the chain, and has no previous block.

Two nodes with different genesis blocks build incompatible chains, even if they apply the same rules. The genesis block must therefore be identical on all nodes.

---

## A deterministic genesis

The `Block::new` method takes the current timestamp, and the block hash depends on the timestamp and the author. Two nodes creating the block at different moments would therefore obtain two different hashes.

To obtain the same block on all nodes, every piece of data contributing to the hash must come from a common source: a genesis file distributed to all nodes before startup.

---

## The genesis file

```json
{
	"consensus": {
		"engine": "dummy",
		"config": { "wait": 500 }
	},
	"timestamp": 0,
	"genesis_identity": {
		"public": "1f0a9c3e...",
		"private": "77b2e410..."
	},
	"coinbase": [
		{ "address": "8693115e...", "amount": 1000 }
	]
}
```

---

## The genesis file

- `consensus` establishes the algorithm, which must be the same for all nodes;
- `timestamp` replaces the current time, making the hash independent of the moment of startup;
- `genesis_identity` is a key pair dedicated solely to the genesis block: the hash depends on the author, which must therefore be common to all nodes. The key is published in the file and confers no right over subsequent blocks;
- `coinbase` assigns the initial amounts, without which no address would have funds to spend.

---

## Generating the genesis file

The `create-config` command also generates the genesis file. The key pair dedicated to the genesis block is distinct from that of the node, while the first initial allocation is assigned to the node itself, so that it has funds:

```rust
pub fn with_genesis_identity(template: &str, key_pair: &KeyPair) -> String {
    let mut genesis: Value = serde_json::from_str(template).expect("Invalid genesis template");

    genesis["genesis_identity"] = identity_json(&ActiveCryptoBackend::generate_keypair());
    genesis["coinbase"][0]["address"] = json!(hex::encode(key_pair.public_key.to_bytes()));

    serde_json::to_string_pretty(&genesis).expect("Unable to serialize the genesis file")
}
```

To start multiple nodes on the same chain, the file generated for one of them must be copied to all the others.

---

## Reading the genesis file

The `consensus` section contains different fields for each algorithm. The `serde` attributes allow it to be represented with an enum, in which the `engine` field selects the variant and the `config` field contains its data:

```rust
#[derive(Deserialize)]
#[serde(tag = "engine", content = "config", rename_all = "lowercase")]
pub enum ConsensusSettings {
    Dummy { wait: u64 },
}
```

---

## Reading the genesis file

The `Genesis` struct mirrors the structure of the file:

```rust
#[derive(Deserialize)]
pub struct Genesis {
    pub consensus: ConsensusSettings,
    pub timestamp: u128,
    pub genesis_identity: NodeIdentity,
    pub coinbase: Vec<GenesisAllocation>,
}
```

---

## Creating the block

The `Block::genesis` method receives the timestamp as a parameter, and sets the height and the previous block hash.

The initial allocations are recorded with a **coinbase** transaction, that is, a transaction without inputs that creates new amounts. A block can contain only one, so each allocation in the file becomes an output of the same transaction.

---

## Creating the block

```rust
pub fn genesis(
    transactions: Vec<Transaction>,
    timestamp: u128,
    author: &PublicKey,
    private_key: &PrivateKey,
) -> Self {
    Self::with_timestamp(
        0,
        Hash::zero(),
        transactions,
        timestamp,
        BlockMetadata::None,
        author,
        private_key,
    )
}
```

---

## Creating the block

```rust
pub fn block(&self) -> Result<Block, Box<dyn Error>> {
    let mut outputs = Vec::new();

    for allocation in &self.coinbase {
        outputs.push(TransactionOutput {
            recipient: parse_public_key(&allocation.address)?,
            amount: allocation.amount,
        });
    }

    let key_pair = self.genesis_identity.key_pair()?;

    Ok(Block::genesis(
        vec![Transaction::new(vec![], outputs)],
        self.timestamp,
        &key_pair.public_key,
        &key_pair.private_key,
    ))
}
```

---

## Exercise

- Make the `create-config` command generate the genesis file;
- Implement `Block::genesis` and the `Genesis` struct, with the `block` method;
- Write a test that builds the block twice from the same file, some time apart, and verifies that the two hashes match.

---

## Starting the node

The `run` command brings together all the components of the node:

1. Reads the `config.json` and `genesis.json` files;
2. Rebuilds the node identity;
3. Creates the chain from the genesis block;
4. Starts the consensus algorithm specified in the genesis file.

---

## Starting the node

```rust
let directory = Path::new(&args.directory);

let config = Config::from_file(directory.join("config.json").to_str().unwrap())?;
let genesis = Genesis::from_file(directory.join("genesis.json").to_str().unwrap())?;

let key_pair = config.node_identity.key_pair()?;
let blockchain = Arc::new(Mutex::new(Blockchain::from_genesis(
    &args.directory,
    genesis.block()?,
)));
```

The blockchain is wrapped in `Arc<Mutex<...>>` because it is shared with the consensus thread.

---

## Starting the node

```rust
let mut consensus = Consensus::new();

match genesis.consensus {
    ConsensusSettings::Dummy { wait } => consensus.start_consensus(
        DummyConsensus::new(key_pair, Duration::from_millis(wait)),
        blockchain,
    ),
}

loop {
    thread::park();
}
```

The consensus runs in a dedicated thread. The final loop keeps the main thread active, so that the process does not terminate.

---

## Running the node

```bash
cargo run -- create-config nodo-1
RUST_LOG=info cargo run -- run nodo-1
```

The `RUST_LOG` variable sets the log detail level. With the value `info` it is possible to observe the addition of blocks to the chain.

---

## Exercise

- Implement the `run` command;
- Create the configuration of a node and start it, verifying that blocks are produced at the rate specified in the genesis file;
- Restart the node and verify that the block author has not changed.

---

## A real algorithm

The first real algorithm to implement is **Proof of Authority**, in which the nodes authorized to produce blocks are known in advance. This makes it possible to work on the consensus rules without introducing mining.

The consensus structure remains unchanged: Proof of Authority is another implementation of the `ConsensusAlgorithm` trait.

---

## Proof of Authority

In **Proof of Authority** the right to produce blocks belongs to a set of known **validators**, identified by their public key.

Participation is limited to the identities recognized by the network. A validator that violates the rules can be identified and removed from the set of authorized validators.

---

## Proof of Authority

It is a model suited to contexts in which the participants know each other, such as private networks, consortia or test networks. Clique (EIP-225) and Aura are two examples of PoA algorithms used in the Ethereum ecosystem.

This model entails strong centralization, but makes it possible to produce blocks at a regular rate without the computational cost of mining.

---

## Validator configuration

Implementing Proof of Authority requires defining:

- The set of authorized validators, which must be the same on all nodes;
- The criterion for assigning the production turn;
- The time interval between blocks.

Each node must be able to determine the expected validator and the production time from the same rules and the same data.

---

## Determinism

A computation on which multiple nodes must agree must be **deterministic**: given the same input data, it must produce the same result on any machine.

A first possible representation of the set of validators is a `HashSet`, which prevents duplicates and allows efficient lookup:

```rust
pub struct ProofOfAuthority {
    authorized_signers: HashSet<PublicKey>,
}
```

Turn assignment requires all nodes to use the same validator order.

---

## Determinism

```rust
use std::collections::HashSet;

fn main() {
    let mut validators = HashSet::new();

    validators.insert("alice");
    validators.insert("bob");
    validators.insert("carol");

    for validator in &validators {
        println!("{validator}");
    }
}
```

The print order may change from one run to the next: in Rust `HashMap` and `HashSet` use a random seed, chosen to protect against collision-based attacks.

---

## Exercise

Run the previous program several times and observe the output.

If two nodes assigned turns by iterating over their own `HashSet`, what would happen?

---

## A sorted set

One solution is to keep the validators in a vector **sorted by the bytes of the public key**.

Sorting allows two nodes with the same set of validators to obtain the same list, regardless of the insertion order.

```rust
pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
}
```

---

## A sorted set

To search for a validator within the sorted vector, binary search can be used. If the validator is not present, the method returns the position at which to insert it while keeping the order:

```rust
fn find_signer(&self, signer: &PublicKey) -> Result<usize, usize> {
    self.authorized_signers
        .binary_search_by_key(&signer.to_bytes(), |s| s.to_bytes())
}

pub fn add_signer(&mut self, signer: &PublicKey) -> bool {
    match self.find_signer(signer) {
        Ok(_) => false,
        Err(position) => {
            self.authorized_signers.insert(position, signer.clone());
            true
        }
    }
}
```

---

## Exercise

- Define the `ProofOfAuthority` struct with the sorted vector of validators and implement `add_signer`, `remove_signer`, `is_signer_valid` and `signers`, which returns the validators as a slice;
- Write a test that adds the same validators in a different order to two instances and verifies that `signers` returns the same result.

---

## Turn assignment

Turn assignment can follow a **round robin** scheme, in which the validators alternate cyclically. The index of the expected validator is obtained by computing the remainder of the division of the block height by the number of validators:

```rust
pub fn expected_signer(&self, block_index: u32) -> Option<&PublicKey> {
    if self.authorized_signers.is_empty() {
        return None;
    }

    let position = block_index as usize % self.authorized_signers.len();

    self.authorized_signers.get(position)
}
```

---

## Turn assignment

`expected_signer` is a **pure function**: it depends only on the height and the set of validators.

Computing the expected validator does not require communication between nodes or clock synchronization. The logic can therefore be verified through a test, without starting threads or network connections.

---

## Exercise

Implement `expected_signer` and write the tests that verify:

- That with no validators the result is `None`;
- That with three validators the turns repeat cyclically according to the height.

---

## Building the block

The struct is completed with the key pair of the local node, absent if the node is not a validator, and with the time interval between blocks:

```rust
pub struct ProofOfAuthority {
    authorized_signers: Vec<PublicKey>,
    signer: Option<KeyPair>,
    block_time: Duration,
}
```

The `create_block` method builds the block with the key of the local validator, and returns an error if the node does not have that key.

---

## Building the block

```rust
fn create_block(
    &self,
    index: u32,
    previous_block_hash: Hash,
    mempool_entries: Vec<MempoolEntry>,
) -> Result<Block, ProofOfAuthorityError> {
    let Some(signer) = &self.signer else {
        return Err(ProofOfAuthorityError::MissingSigner);
    };

    let transactions = mempool_entries.into_iter().map(|entry| entry.tx).collect();

    Ok(Block::new(
        index,
        previous_block_hash,
        transactions,
        BlockMetadata::PoA,
        &signer.public_key,
        &signer.private_key,
    ))
}
```

---

## Verifying the block

The `verify_block` method checks that the block author belongs to the set of validators and that the signature matches its public key:

```rust
fn verify_block(&self, block: &Block) -> bool {
    let public_key = &block.author;

    if !self.is_signer_valid(public_key) {
        warn!(
            "Block {} was signed by an invalid author",
            block.print_hash()
        );
        return false;
    }

    ActiveCryptoBackend::verify(&block.hash.as_bytes(), &block.signature, &public_key)
}
```

---

## Interval between blocks

The turn assignment rule allows each validator to produce a block as soon as the previous one is received, without imposing a waiting interval.

To limit the production rate, a **block time** is defined, that is, the minimum interval between two consecutive blocks.

---

## Interval between blocks

If each node measured time from the last block it produced, each would have a different reference.

Nodes can use the **timestamp of the last block** of the chain as a common reference. From that moment at least one block time must elapse before the next block is produced.

```rust
fn has_block_time_elapsed(&self, last_block_timestamp: u128) -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    now.saturating_sub(last_block_timestamp) >= self.block_time.as_millis()
}
```

---

## Empty blocks

When the mempool is empty, there are two possible behaviors:

- Skipping block production saves space, but stops the height from advancing. In this case the chain does not make it possible to observe whether the validators are still active;
- Producing an empty block takes up space, but allows the chain to advance and the turn to pass to the next validator.

The implementation will use the second option, since producing a PoA block does not require mining.

---

## Producing the block

```rust
fn should_produce_block(&self, blockchain: &Blockchain) -> bool {
    let Some(signer) = &self.signer else {
        return false;
    };

    if !blockchain.is_initialized() {
        return false;
    }

    if self.expected_signer(blockchain.current_index() + 1) != Some(&signer.public_key) {
        return false;
    }

    self.has_block_time_elapsed(blockchain.get_current_block().timestamp)
}
```

---

## The wait

The consensus thread must include a wait between two consecutive checks of the production conditions. A wait equal to the block time could delay production by a whole interval, if the check occurred just before the deadline.

To reduce this delay, the wait is a fraction of the block time:

```rust
const POLLS_PER_BLOCK_TIME: u32 = 10;

fn wait(&mut self) {
    sleep(self.block_time / POLLS_PER_BLOCK_TIME);
}
```

---

## Exercise

- Add the `signer` and `block_time` fields, the latter with the corresponding parameter in `ProofOfAuthority::new`, and implement `set_signer`, which sets the local key only if authorized, `create_block`, `verify_block`, `should_produce_block` and `wait`;
- Write a test that starts two `Consensus` instances with two different validators on the **same** blockchain, shared with `Arc<Mutex<Blockchain>>`, and verifies that each block is signed by the expected validator.

---

## Validators in the genesis

The set of validators must be the same on all nodes and known before the chain starts. The genesis file, identical for all nodes, is the place to define it:

```json
{
	"consensus": {
		"engine": "poa",
		"config": {
			"block_time": 5000,
			"validators": [
				"8693115e088ddb7c82de4d0f450d306e3197be5e3465dd2d11a3ce333f354efe"
			]
		}
	}
}
```

---

## Starting a validator

The node registers the validators read from the genesis and sets its own identity as the signer. A node absent from the list is started without producing blocks:

```rust
ConsensusSettings::Poa {
    block_time,
    validators,
} => {
    let mut poa = ProofOfAuthority::new(Duration::from_millis(block_time));

    for validator in &validators {
        poa.add_signer(&parse_public_key(validator)?);
    }

    poa.set_signer(&key_pair);

    consensus.start_consensus(poa, blockchain);
}
```

---

## Exercise

- Add the `Poa` variant to `ConsensusSettings`, with the `block_time` and `validators` fields, and handle it in the `run` command;
- Insert the public key of the node in the list of validators, start the node and observe block production;
- Remove the key from the list, start the node again and verify that it does not produce blocks.

---

## Open questions

The implementation allows validators to take turns producing blocks. Still to be addressed:

- Verifying that turns are respected in the blocks produced;
- The remuneration of validators for the work done and the criteria for assigning it.
