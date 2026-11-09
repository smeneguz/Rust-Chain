---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 18

Proof of Work

---

## An open network

In Proof of Authority, the right to produce blocks derives from a list of known validators. In an open network no such list exists, and anyone can participate by creating an arbitrary number of identities.

The right to produce a block must therefore depend on a resource that cannot be multiplied at will.

In **Proof of Work**, that resource is computing power: producing a block requires proving that a certain amount of work has been done.

---

## The puzzle

The hash of a piece of data cannot be predicted, and the only way to obtain one with a given characteristic is to try different values.

The **miner** modifies a number contained in the block, called the **nonce**, until the block hash begins with a certain number of zero bits, called the **difficulty**.

| Difficulty | Expected attempts |
| ---------- | ----------------- |
| 8          | 256               |
| 16         | 65,536            |
| 24         | 16,777,216        |

Each additional bit doubles the expected work, while verification always requires a single hash.

---

## Block metadata

Difficulty and nonce are recorded in the metadata, which contributes to the block hash. The proof thus remains tied to the block for which it was computed:

```rust
pub enum BlockMetadata {
    None,
    PoA,
    PoW { difficulty: u32, nonce: u64 },
}
```

```rust
BlockMetadata::PoW { difficulty, nonce } => {
    let mut hasher = ActiveCryptoHasher::new();

    hasher.update(&difficulty.to_le_bytes());
    hasher.update(&nonce.to_le_bytes());

    hasher.finalize()
}
```

---

## Counting bits

The `leading_zeros` method returns the number of leading zero bits of a byte. Counting continues until a nonzero byte is encountered:

```rust
pub fn leading_zero_bits(bytes: &[u8]) -> u32 {
    let mut total = 0;

    for byte in bytes {
        total += byte.leading_zeros();

        if *byte != 0 {
            break;
        }
    }

    total
}
```

---

## The candidate block

Signing a block is far more expensive than computing a hash, and the signature depends on the final hash. Mining therefore operates on a **candidate**, which contains the block data but not the signature:

```rust
struct Candidate {
    index: u32,
    previous_block_hash: Hash,
    transactions: Vec<Transaction>,
    timestamp: u128,
    difficulty: u32,
    nonce: u64,
}
```

The signature is applied only once, after the nonce has been found.

---

## Searching for the nonce

```rust
fn search(&mut self, author: &PublicKey, attempts: u64) -> bool {
    for _ in 0..attempts {
        let hash = Block::create_hash(
            self.index,
            self.previous_block_hash,
            &self.transactions,
            self.timestamp,
            author,
            &self.metadata(),
        );

        if leading_zero_bits(hash.as_bytes()) >= self.difficulty {
            return true;
        }

        self.nonce = self.nonce.wrapping_add(1);
    }

    false
}
```

---

## Verification

Finding the nonce requires many attempts, while anyone can check it immediately:

```rust
fn verify_block(&self, block: &Block) -> bool {
    let BlockMetadata::PoW { difficulty, .. } = block.metadata else {
        return false;
    };

    block.is_valid() && leading_zero_bits(block.hash.as_bytes()) >= difficulty
}
```

The `is_valid` method recomputes the block hash and therefore prevents declaring a hash that does not match the content.

---

## Exercise

- Add the `PoW` variant to `BlockMetadata` and implement `leading_zero_bits`;
- Define `Candidate`, with the `metadata`, `search`, and `into_block` methods, making `Block::create_hash` and `Block::with_timestamp` visible within the crate with `pub(crate)`;
- Implement `ConsensusAlgorithm` for a new `ProofOfWork` struct, in `consensus/proof_of_work.rs`, whose `create_block` searches for the nonce until it finds it;
- Write the tests that verify a block mined at difficulty 8 and the rejection of a block lacking the declared work.

---

## Mining and the chain

The consensus thread keeps exclusive access to the blockchain for the entire duration of `step`. If the nonce search took place in a single operation, during mining:

- The console could not read balances;
- The network could not add transactions and blocks;
- The miner would continue working on an obsolete block, even after receiving a block at the same height.

---

## Mining in steps

The search is divided into short steps. At each `step`, the miner tries a limited number of nonces and keeps the candidate, then releases access to the chain:

```rust
const ATTEMPTS_PER_STEP: u64 = 1_000;
```

```rust
pub struct ProofOfWork {
    author: KeyPair,
    settings: ProofOfWorkSettings,
    difficulty: u32,
    candidate: Option<Candidate>,
}
```

The value determines the maximum time other threads wait for the chain. The `wait` method must contain a 1-millisecond pause: without it, the thread would immediately reacquire the chain, and the console and network would be unable to access it.

---

## Mining in steps

The candidate is kept only if it is still linked to the last block of the chain. Otherwise, it is replaced:

```rust
let tip = blockchain.get_current_block().hash;

let mut candidate = match self.candidate.take() {
    Some(candidate) if candidate.previous_block_hash == tip => candidate,
    _ => {
        let entries = self
            .select_mempool_entries_for_block(blockchain.get_mempool());

        self.build_candidate(blockchain.current_index() + 1, tip, entries)
    }
};
```

---

## Mining in steps

If the nonce has not been found, the candidate is kept for the next step. Otherwise, the block is signed and added to the chain:

```rust
if !candidate.search(&self.author.public_key, ATTEMPTS_PER_STEP) {
    self.candidate = Some(candidate);
    return;
}

let block = candidate.into_block(&self.author);

if self.verify_block(&block) {
    blockchain.add_block(block);
}
```

---

## Exercise

- Implement `step` for `ProofOfWork`, keeping the candidate between one step and the next;
- Write a test in which a single step at high difficulty produces no block and keeps the candidate;
- Write a test in which the candidate is replaced when the chain advances.

---

## The block reward

Mining has a real cost in energy and hardware, and block production must be remunerated to attract participants.

Unlike in Proof of Authority, the miner therefore receives a fixed **block reward**, which creates new funds, in addition to the fees of the included transactions.

In Bitcoin, the block reward halves every 210,000 blocks, and the total amount of funds consequently has a maximum limit.

---

## The block reward

The candidate contains a coinbase that pays the miner the block reward and the fees:

```rust
let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
let mut transactions = vec![Transaction::coinbase(
    index,
    vec![TransactionOutput {
        recipient: self.author.public_key.clone(),
        amount: self.settings.block_reward + fees,
    }],
)];

transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));
```

---

## The coinbase limit

Nodes reject a coinbase that exceeds the block fees. The rule must include the block reward, which every node knows from the genesis file:

```rust
pub fn set_block_reward(&mut self, block_reward: u64) {
    self.block_reward = block_reward;
}
```

```rust
match (
    coinbase.get_output_total(),
    self.calculate_block_fees(block),
) {
    (Some(total), Ok(fees)) => fees
        .checked_add(self.block_reward)
        .is_some_and(|limit| total <= limit),
    _ => false,
}
```

---

## Exercise

- Define `ProofOfWorkSettings`, with the fields `initial_difficulty`, `block_reward`, `target_block_time`, and `adjustment_interval`, and add the coinbase to `build_candidate`;
- Implement `set_block_reward` and update the coinbase limit;
- Write a test that verifies the miner's balance after a block containing a transfer;
- Write a test that verifies the rejection of a coinbase greater than the block reward and fees.

---

## Choosing the consensus

The genesis file selects Proof of Work and defines its parameters, which must be identical on all nodes:

```json
{
	"consensus": {
		"engine": "pow",
		"config": {
			"difficulty": 16,
			"reward": 50,
			"block_time": 5000,
			"adjustment_interval": 10
		}
	}
}
```

---

## Nodes that do not mine

Not all nodes need to take part in mining: a node can simply verify and propagate blocks. The choice is local and is made in the `config.json` file, where the field is optional and defaults to `true` when absent:

```json
{
	"mining": false
}
```

The `run` command registers the rules and the block reward in any case, because a node that does not mine must also verify the blocks it receives.

---

## Difficulty adjustment

The computing power of the network varies over time. At constant difficulty, an increase in miners would shorten the interval between blocks, and a decrease would lengthen it.

Difficulty must therefore adapt to the behavior of the network, according to a rule that every node can apply from the chain alone.

In Bitcoin, difficulty is recalculated every 2016 blocks to maintain an average interval of 10 minutes.

---

## Difficulty adjustment

Difficulty is expressed in bits, and each bit doubles the work. The rule therefore adds or removes one bit if the elapsed time differs from the target by more than a factor of two:

```rust
pub fn adjust_difficulty(current: u32, elapsed_ms: u128, target_ms: u128) -> u32 {
    if elapsed_ms < target_ms / 2 {
        current + 1
    } else if elapsed_ms > target_ms * 2 {
        current.saturating_sub(1).max(1)
    } else {
        current
    }
}
```

---

## The expected difficulty

Between one recalculation and the next, the difficulty remains that of the previous block:

```rust
let Ok(previous) = blockchain.get_block_with_index(index - 1) else {
    return self.settings.initial_difficulty;
};

let BlockMetadata::PoW { difficulty, .. } = previous.metadata else {
    return self.settings.initial_difficulty;
};

let interval = self.settings.adjustment_interval;

if index <= interval || index % interval != 0 {
    return difficulty;
}
```

---

## The expected difficulty

The first interval is ignored, because it would be measured from the timestamp of the genesis block. In the others, the elapsed time is measured between the first and the last block:

```rust
let Ok(first) = blockchain.get_block_with_index(index - interval) else {
    return difficulty;
};

adjust_difficulty(
    difficulty,
    previous.timestamp.saturating_sub(first.timestamp),
    self.settings.target_block_time.as_millis() * (interval - 1) as u128,
)
```

An interval of `n` blocks comprises `n - 1` waits, hence the multiplier applied to the target time.

---

## Verification against the chain

The difficulty declared by a block must be compared with the expected one, otherwise a miner could declare an easier target. The check requires access to the chain, so the trait provides a new method:

```rust
fn verify_block_in_chain(&self, _blockchain: &Blockchain, block: &Block) -> bool {
    self.verify_block(block)
}
```

The default implementation preserves the behavior of the other algorithms. The closure registered in the chain also receives the blockchain now:

```rust
pub type BlockVerifier = Box<dyn Fn(&Blockchain, &Block) -> bool + Send>;
```

---

## Verification against the chain

Adjustment relies on timestamps, which are declared by miners. A fabricated timestamp could reduce the difficulty, so it must respect two limits:

```rust
fn verify_block_in_chain(&self, blockchain: &Blockchain, block: &Block) -> bool {
    let BlockMetadata::PoW { difficulty, .. } = block.metadata else {
        return false;
    };

    let Ok(previous) = blockchain.get_block_with_index(block.index - 1) else {
        return false;
    };

    self.verify_block(block)
        && difficulty == self.expected_difficulty(blockchain, block.index)
        && block.timestamp >= previous.timestamp
        && block.timestamp <= now_ms() + MAX_FUTURE_DRIFT_MS
}
```

---

## Exercise

- Add the `Pow` variant to `ConsensusSettings` and the `mining` field to the configuration, and handle them in the `run` command;
- Implement `adjust_difficulty`, `expected_difficulty`, and `verify_block_in_chain`, with a `MAX_FUTURE_DRIFT_MS` of 60 seconds, and use the expected difficulty in `step`, before building a new candidate, logging each change with `info!`.

---

## Exercise

- Write the tests that verify difficulty adjustment, the rejection of an incorrect difficulty, and the rejection of a timestamp too far in the future;
- Start a miner with difficulty 10 and a block time of 500 ms, and a second node with `"mining": false`;
- Observe the increase in difficulty with `RUST_LOG=info` and compare the balances on the two nodes.

---

## Exercise

Enable mining on both nodes, at low difficulty, and leave them running for a few seconds.

Compare the hashes of the blocks at the same height and the balances of the two nodes: what can be observed?

---

## Two miners

In Proof of Work, no rule determines who must produce the next block, and two miners can find a valid nonce at almost the same moment.

Both blocks are correct, but they occupy the same height. Each node keeps the one received first and rejects blocks built on the other.

The nodes thus continue on different chains, with no way of returning to agreement.

---

## Open questions

The network is able to produce and verify blocks without a list of validators. The following remain to be addressed:

- The choice between different chains, based on total work;
- Restoring the state when a node switches from one chain to another.
