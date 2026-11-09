---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 19

Forks and chain selection

---

## Forks

Two miners can find a valid block at the same height before receiving the other's block. Neither has made an error, but the chain splits into two branches, which is called a **fork**:

```
                  ┌── A1 ── A2
genesis ── G1 ────┤
                  └── B1 ── B2 ── B3
```

In a network with propagation delays, this situation is inevitable. Nodes must therefore have a rule that, from the same data, leads them to choose the same branch.

---

## Chain selection

The most intuitive rule is to follow the longest chain. Difficulty can vary, however, and length does not indicate the work actually done:

| Branch | Blocks | Difficulty | Expected work |
| ------ | ------ | ---------- | ------------- |
| A      | 1      | 8          | 256           |
| B      | 2      | 1          | 4             |

An attacker could build many easy blocks. Each node therefore follows the chain with the **most accumulated work**.

---

## The work of a block

The work of a block is the number of attempts expected to find it:

```rust
pub fn work(&self) -> u128 {
    match self {
        BlockMetadata::PoW { difficulty, .. } => {
            1u128.checked_shl(*difficulty).unwrap_or(u128::MAX)
        }
        BlockMetadata::None | BlockMetadata::PoA => 0,
    }
}
```

The `checked_shl` method returns `None` if the shift reaches or exceeds the size of the type. Blocks from the other algorithms have no work: they never compete, and a Proof of Authority chain does not undergo reorganizations.

---

## Reverting a block

Its outputs are removed, and those it spent become available again:

```rust
pub fn revert_block(&mut self, block: &Block) {
    for tx in block.transactions.iter().rev() {
        for output_index in 0..tx.outputs.len() as u32 {
            self.utxos.remove(&UtxoRef {
                transaction_hash: tx.hash,
                output_index,
            });
        }

        for input in &tx.inputs {
            if let Some(utxo) = self.utxos.get_mut(&UtxoRef::from_input(input)) {
                utxo.spent_in_block = None;
            }
        }
    }
}
```

---

## Exercise

- Implement `BlockMetadata::work` and a `Block::has_required_work` method, which verifies the declared proof without accessing the chain;
- Implement `UtxoSet::revert_block`;
- Write a test that applies a block to the set of outputs, reverts it, and verifies that the balances return to their initial values.

---

## Competing blocks

So far, a block at an already occupied height is discarded, so a fork remains permanent. A competing block must instead be stored, since its branch could become the one with the most work:

```rust
fn is_competing_block(&self, block: &Block) -> bool {
    block.metadata.work() > 0
        && self.is_initialized()
        && block.previous_block_hash != self.get_current_block().hash
        && self.has_block(&block.previous_block_hash)
}
```

A block is competing if its parent is known but is not the last block of the chain. The public `has_block` method looks up a hash both in the chain and among competing blocks, and `add_block` discards already known blocks first.

---

## Competing blocks

Blocks are stored alongside the chain, in the `side_blocks` field, a map indexed by hash. The proof is checked before saving them, so that occupying this memory has a cost for those sending the blocks:

```rust
fn add_side_block(&mut self, block: Block) -> bool {
    if !block.has_required_work() || self.side_blocks.len() >= MAX_SIDE_BLOCKS {
        warn!("Competing block {} discarded", block.print_hash());
        return false;
    }

    let hash = block.hash;

    self.side_blocks.insert(hash, block);
    self.try_reorganize(hash);

    true
}
```

---

## Comparing branches

Starting from the new block, the branch is followed back until a block of the main chain is encountered, which is the **common ancestor**. Only the blocks after the ancestor are compared:

```rust
let mut branch = Vec::new();
let mut cursor = tip;

while let Some(block) = self.side_blocks.get(&cursor) {
    cursor = block.previous_block_hash;
    branch.push(block.clone());
}
```

---

## Comparing branches

If the traversal does not reach the main chain, the branch is incomplete and the comparison is postponed. Otherwise, a branch replaces the chain only if it has **strictly more** work: in a tie, the node stays on the chain it already follows.

```rust
let Some(&ancestor) = self.block_by_hash.get(&cursor) else {
    return;
};

branch.reverse();

if total_work(&branch) > total_work(&self.blocks[ancestor + 1..]) {
    self.reorganize(ancestor, branch);
}
```

---

## Reorganization

Switching to the heavier branch, called a **reorganization**, involves:

- Detaching the blocks after the ancestor and reverting their effects;
- Applying the blocks of the new branch, validating each of them;
- Restoring the original chain, if a block is rejected;
- Returning the transactions of the abandoned blocks to the mempool.

Validation can only take place at this point, because the expected difficulty and the spendable outputs depend on the branch the block is on.

---

## Reorganization

```rust
let mut removed = Vec::new();

while self.blocks.len() > ancestor + 1 {
    removed.extend(self.detach_tip());
}

for (position, block) in branch.iter().enumerate() {
    if !self.can_attach(block) {
        self.side_blocks.remove(&block.hash);

        for _ in 0..position {
            self.detach_tip();
        }

        for block in removed.into_iter().rev() {
            self.attach_block(block);
        }

        return;
    }

    // ...
}
```

---

## Reorganization

If the block is accepted, it leaves the competing blocks and enters the chain. At the end of the loop, the new branch has been applied in full:

```rust
for (position, block) in branch.iter().enumerate() {
    // ...

    self.side_blocks.remove(&block.hash);
    self.attach_block(block.clone());
}
```

---

## Returning to the mempool

A transaction contained in an abandoned block is no longer confirmed. If it is still valid on the new branch it returns to pending, while the abandoned blocks are kept among the competing ones:

```rust
for block in removed {
    for tx in block.transactions.iter().filter(|tx| !tx.is_coinbase_tx()) {
        self.add_transaction(tx.clone());
    }

    self.side_blocks.insert(block.hash, block);
}
```

Coinbases are not recovered: the block reward of the abandoned block no longer exists.

---

## Exercise

- Add `side_blocks` to `Blockchain` and implement `has_block`, `is_competing_block`, and `add_side_block`, with a `MAX_SIDE_BLOCKS` of 1024, invoking them in `add_block` after `is_valid`;
- Separate the `can_attach` and `attach_block` methods from `add_block`, and implement `detach_tip`, `try_reorganize`, and `reorganize`;
- Write the tests that verify the switch to the branch with more work, staying on a shorter but heavier chain, the return to the mempool, and the restore in the presence of an invalid branch.

---

## The block store and reorganization

The block store is a file to which lines are appended, while a reorganization replaces blocks already written.

Rewriting the file in place is dangerous: an interruption would leave an incomplete store. The new chain is therefore written to a temporary file, which replaces the original through a **rename**, an atomic operation: after an interruption the file contains the previous version or the new one, never a mix of the two.

At the end the file is reopened, because the previous descriptor refers to the replaced file. The genesis block is not part of the store, so the method receives `&self.blocks[1..]`.

---

## The block store and reorganization

```rust
pub fn rewrite(&mut self, blocks: &[Block]) -> io::Result<()> {
    let temporary = self.path.with_extension("tmp");
    let mut file = File::create(&temporary)?;

    for block in blocks {
        file.write_all(to_line(block)?.as_bytes())?;
    }

    file.sync_data()?;
    fs::rename(&temporary, &self.path)?;

    self.file = open_for_append(&self.path)?;

    Ok(())
}
```

---

## Synchronization between branches

Until now, a node requested the blocks after its own last block. If the two nodes are on different branches, those blocks do not link to anything known.

The request therefore starts from a few blocks before the last one, in order to include the common ancestor:

```rust
let current_index = self.blockchain.lock().unwrap().current_index();
let from_index = current_index.saturating_sub(SYNC_OVERLAP) + 1;
```

The value of `SYNC_OVERLAP` determines the maximum depth of a fork from which a node can recover.

---

## Synchronization between branches

A received block requires synchronization if its parent is unknown, regardless of its height:

```rust
let is_missing_parent = {
    let mut blockchain = self.blockchain.lock().unwrap();
    let is_missing_parent = !blockchain.has_block(&block.previous_block_hash);

    blockchain.add_block(block);

    is_missing_parent
};
```

A reorganization can also reduce the height of the chain, if the winning branch is shorter. The height of the last announced block must therefore be brought back within the current height, so as not to suppress subsequent blocks.

---

## Exercise

- Implement `BlockStore::rewrite` and use it at the end of a reorganization;
- Modify synchronization so that it includes `SYNC_OVERLAP` blocks, with a value of 64, and activates when a parent is unknown;
- Start two miners on the same network, at low difficulty and one second apart, and compare the `chain.jsonl` files to verify that they converge on the same blocks;
- Start two isolated miners for a few seconds, without exceeding 64 blocks, stop them, connect them to each other, and verify that they adopt a single chain.

---

## Probabilistic finality

A reorganization can undo a transaction already included in a block. Each subsequent block, however, makes this less likely, because an alternative branch would have to exceed all the accumulated work.

For this reason a payment is considered final after a certain number of **confirmations**, for example six blocks in Bitcoin.

---

## The 51% attack

Whoever controls the majority of the computing power can secretly produce a heavier branch and publish it later, undoing transactions already confirmed.

Such an attacker, however, cannot steal the funds of others or create money beyond the block reward: the validity rules continue to be enforced by every node, and a block that violates them is rejected regardless of the work that accompanies it.

---

## Open questions

Nodes now converge on a single chain, even after a network split. One issue remains to be addressed:

- The verification of a payment by a client that cannot download all the blocks.
