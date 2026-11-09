---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 17

Attacks on blocks

---

## Received blocks

A block is produced by a single node and applied by all the others, and it is therefore a more attractive target than a single transaction: whoever manages to get one accepted modifies the state of every node.

A node must therefore ascertain who produced the block, whether that party had the right to do so, and whether its content complies with the rules.

Here too, each gap is exploited by modifying one's own client, and closed by a defense verified with a test that reproduces the attack.

---

## Forged blocks

A block declares its author and carries a signature, which no node checks on receipt. A client can therefore publish a block in the name of another key:

```rust
let block = Block::new(
    index,
    previous_block_hash,
    transactions,
    BlockMetadata::PoA,
    &victim.public_key,
    &attacker.private_key,
);
```

---

## Forged blocks

Signature verification does not depend on the state of the chain and therefore belongs in the `is_valid` method of the block:

```rust
fn has_valid_signature(&self) -> bool {
    ActiveCryptoBackend::verify(
        &self.hash.as_bytes(),
        &self.signature,
        &self.author,
    )
}
```

---

## Consensus rules

The `verify_block` method applies only to blocks produced by the node itself. A block received from the network is not subject to any consensus rule: anyone can produce blocks, even without being a validator.

The method checks that the author is a validator, but not that it is the author's turn:

```rust
if self.expected_signer(block.index) != Some(public_key) {
    warn!(
        "Block {} was signed by a validator out of turn",
        block.print_hash()
    );
    return false;
}
```

---

## Consensus rules

The `Blockchain` struct does not know the algorithm in use, and consensus runs in its own thread. The algorithm can provide its own rules in the form of a closure, which the chain applies to every block:

```rust
pub type BlockVerifier = Box<dyn Fn(&Block) -> bool + Send>;

pub fn set_block_verifier(&mut self, verifier: BlockVerifier) {
    self.block_verifier = Some(verifier);
}
```

The `Send` bound allows the blockchain to be shared between threads.

---

## Consensus rules

The `validate_block` method applies the closure to all blocks except the genesis block, which is not signed by a validator:

```rust
if !block.is_genesis_block() && !self.is_accepted_by_verifier(block) {
    return false;
}
```

```rust
fn is_accepted_by_verifier(&self, block: &Block) -> bool {
    match &self.block_verifier {
        Some(verifier) => verifier(block),
        None => true,
    }
}
```

---

## Consensus rules

The `run` command registers the rules before starting the network, so that blocks obtained through synchronization are verified as well:

```rust
let poa = create_proof_of_authority(&genesis.consensus, &key_pair)?;

if let Some(poa) = &poa {
    let rules = poa.clone();

    blockchain
        .lock()
        .unwrap()
        .set_block_verifier(Box::new(move |block| rules.verify_block(block)));
}
```

The `ProofOfAuthority` struct must implement `Clone`, since the consensus thread uses an instance of it.

---

## The coinbase

No node checks the amount of a coinbase. A validator can therefore assign itself an arbitrary amount:

```rust
let coinbase = Transaction::coinbase(index, vec![TransactionOutput {
    recipient: signer.public_key.clone(),
    amount: 1_000_000,
}]);
```

The coinbase must comply with three rules: occupy the first position, indicate the height of its own block, and not exceed the fees of the included transactions.

---

## The coinbase

```rust
pub fn check_block_coinbase(&self, block: &Block) -> bool {
    if block.is_genesis_block() {
        return true;
    }

    let position = block.transactions.iter().position(|tx| tx.is_coinbase_tx());

    let Some(position) = position else {
        return true;
    };

    let coinbase = &block.transactions[position];

    if position != 0 || coinbase.coinbase_block_index != Some(block.index) {
        return false;
    }

    // ...
}
```

---

## The coinbase

The sum of the outputs is finally compared with the block fees:

```rust
match (
    coinbase.get_output_total(),
    self.calculate_block_fees(block),
) {
    (Some(total), Ok(fees)) => total <= fees,
    _ => false,
}
```

The check takes place after verification of the totals, which guarantees that the fee calculation is correct.

---

## Exercise

- Publish a block in the name of another validator, an out-of-turn block, and a block with a coinbase of 1,000,000;
- Implement the block signature verification, the turn check, `set_block_verifier`, and `check_block_coinbase`;
- Write a test for each of the attacks;
- Repeat the attacks and verify that the blocks are rejected.

---

## Out-of-order blocks

On the network, blocks can arrive in an order different from that of production. A later block is stored until the missing ones arrive, but it is first validated against the current state of the chain.

If the block spends an output created by a block not yet received, the output appears not to exist and the block is discarded, even if it is correct.

Before storing a block, only what does not depend on the chain can be checked.

---

## Out-of-order blocks

The `add_block` method is restructured according to this distinction:

```rust
if !block.is_valid() {
    return false;
}

// Storing later blocks until the earlier ones arrive

if !self.validate_block(&block) {
    return false;
}
```

The `validate_block` method runs when the block can be linked to the chain, including for blocks stored while waiting.

---

## Exercise

- Restructure the `add_block` method;
- Write a test in which the second of two consecutive blocks, which spends an output created by the first, arrives before it;
- Verify that at the end the chain contains both blocks.

---

## The absent validator

The turn depends only on the height of the block: if a validator disconnects, no other validator can produce the block that falls to it, and the chain stops.

This behavior does not stem from an error, but from a choice between the two properties of a consensus algorithm:

- **Safety** is preserved: each height corresponds to a single producer, and nodes cannot diverge;
- **Liveness** is sacrificed: the absence of a single validator halts the network.

---

## The absent validator

Allowing another validator to take over after a certain time restores liveness but introduces a risk: a late block and the substitute's block can occupy the same height.

Real algorithms address the problem in different ways. In Clique (EIP-225), a validator can sign out of turn with a random delay, and the choice between two chains is based on a weight assigned to in-turn blocks.

---

## Discussion

- Which of safety and liveness is preferable for a payment network? And for an event-logging system?
- What rules would be needed to allow a validator to take over for an absent one?
- How should the network react to a validator that signs two different blocks at the same height?

---

## Summary

| Item            | Verification                                                     |
| --------------- | ---------------------------------------------------------------- |
| Input           | The output exists, is unspent, and belongs to the indicated key  |
| Input signature | Matches the key and covers the outputs                           |
| Transaction     | Hash recomputed, totals correct and representable                |
| Block           | Hash recomputed, author signature, consensus rules               |
| Coinbase        | First position, correct height, within the fees                  |

---

## Open questions

The network of known validators now rejects messages that violate the rules. The following remain to be addressed:

- Opening the network to participants not known in advance;
- The criterion for establishing the right to produce a block without a list of validators;
- The choice between different chains, a need that can arise in an open network even in the absence of attacks.
