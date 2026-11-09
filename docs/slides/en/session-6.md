---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 6

Blocks, mempool, and block creation

---

## Blocks

Transactions sent to the network are collected, according to certain rules, into **blocks**.

A block is a data structure that contains a set of validated transactions, a reference to the previous block in the chain (through the hash of the previous block), a timestamp, and other metadata.

---

## Blocks

Although each blockchain may have different logic and different goals, the structure of blocks generally includes:

-   An **index** or **height** of the block, which indicates the position of the block in the blockchain;
-   A **hash of the previous block**, which links the current block to the previous one, guaranteeing the integrity of the chain;
-   A **timestamp**, which indicates the moment the block was created;
-   A **list of transactions**, which contains all the transactions included in the block;
-   A **hash** of the current block, computed from the content of the block itself;

---

## Verifying a block

Whenever a node receives a new block, it should verify the validity of the block, checking:

-   That the hash of the previous block matches the hash of the previous block actually present in the chain;
-   That all the transactions contained in the block are valid and correctly signed;
-   That the block does not contain duplicate or invalid transactions;
-   That the _inputs_ of the transactions are actually spendable and have not already been spent in previous transactions;
-   That the hash of the block is computed correctly from the content of the block itself;

---

## The blockchain

The blockchain, in its simplest form, is a data structure that contains the _array_ of blocks belonging to it, and usually also other supporting structures, such as a map of _UTXOs_ to quickly verify whether transaction inputs can be spent.

---

## The block structure

The block contains the data that links it to the chain and the transactions included. The `author` and `signature` fields identify who produced it:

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

---

## The block hash

The hash is computed over the fields of the block and the hashes of its transactions:

```rust
let mut hasher = ActiveCryptoHasher::new();

hasher.update(&index.to_le_bytes());
hasher.update(&previous_block_hash.as_bytes());
hasher.update(&timestamp.to_le_bytes());
hasher.update(&author.to_bytes());
hasher.update(&metadata.hash().as_bytes());

for tx in transactions {
    hasher.update(&tx.hash.as_bytes());
}

hasher.finalize()
```

---

## Exercise

- Define `Block` and the `BlockMetadata` enum, with only the `None` variant;
- Implement `Block::new`, which acquires the timestamp, computes the hash, and signs it with the author's key;
- Implement `is_valid`, which recomputes the hash of the block and checks that there are no duplicate transactions or inputs;
- Write a test that creates two linked blocks and verifies their validity.

---

## The chain

The `Blockchain` struct stores the blocks in order, and a map makes it possible to find them from their hash:

```rust
pub struct Blockchain {
    id: String,
    blocks: Vec<Block>,
    block_by_hash: HashMap<Hash, usize>,
}
```

The `add_block` method adds a block only if it is valid, if its height follows that of the last block, and if its parent is present in the chain.

---

## Out-of-order blocks

On the network, a block can arrive before its parent. Blocks that cannot yet be linked are stored, grouped by parent hash, and linked as soon as possible:

```rust
pending_blocks: HashMap<Hash, HashSet<Block>>,
```

The number of blocks stored for each parent is limited, to avoid uncontrolled memory consumption.

---

## Exercise

- Define `Blockchain` and implement `add_block`, `current_index`, `get_current_block`, and `is_initialized`;
- Write the tests that verify the addition of the genesis block and of several consecutive blocks;
- Add the handling of out-of-order blocks, and a test that adds the blocks in reverse order and verifies the resulting chain.

---

## Unspent outputs

To quickly verify whether an input can be spent, the node maintains the set of outputs, with an indication of the block that spent them, if any:

```rust
pub struct UtxoRef {
    pub transaction_hash: Hash,
    pub output_index: u32,
}

pub struct Utxo {
    pub output: TransactionOutput,
    pub spent_in_block: Option<u32>,
}

pub struct UtxoSet {
    pub utxos: HashMap<UtxoRef, Utxo>,
}
```

---

## Updating the state

An accepted block marks as spent the outputs referenced by its inputs, and adds its own:

```rust
for tx in &block.transactions {
    for input in &tx.inputs {
        self.mark_as_spent(&UtxoRef::from_input(input), block.index);
    }

    for (index, output) in tx.outputs.iter().enumerate() {
        self.add_utxo(
            UtxoRef {
                transaction_hash: tx.hash,
                output_index: index as u32,
            },
            output,
        );
    }
}
```

---

## Exercise

- Define `UtxoRef`, `Utxo`, and `UtxoSet`, and implement `update_utxos_for_block`;
- Update the set at every block added to the chain;
- Reject blocks whose inputs refer to nonexistent or already spent outputs, and those whose transactions spend more than their inputs.

---

## The Mempool

Within each node of the blockchain network there is a data structure called the **mempool** (short for "memory pool"), whose purpose is to collect and _temporarily_ store the transactions arriving from other nodes.

---

## The Mempool

When a client proposes a new transaction, it is normally sent to the node the client is connected to. That node, after verifying the validity of the transaction, inserts it into its own mempool and _propagates_ it to the other nodes of the network.

---

## The Mempool

Each node receives transactions from the other nodes and, after verifying them individually, inserts them into its own mempool and then propagates them further to all the nodes it is connected to, except the node from which it received the transaction.

The mempools of all the nodes do not necessarily contain the same transactions, since the propagation of transactions can be affected by various factors such as network latency, node filtering policies, and the capacity of the mempool itself.

---

## The Mempool

The Mempool is fundamental to the operation of the blockchain, since it is used by the nodes that produce blocks to select the transactions to include in the next block.

Once a block is created and added to the blockchain, the transactions included in that block are removed from the mempool of all the nodes of the network as soon as they accept the block.

---

## The Mempool

The structure of the mempool must therefore provide:

-   An efficient mechanism for inserting and removing individual transactions;
-   A way to sort transactions by specific criteria, such as priority or fees paid;
-   A system to handle the limited capacity of the mempool, for example by removing the lowest-priority transactions when space runs out;
-   A method to remove all the transactions that have been included in a block just added to the blockchain;

---

## The Mempool

A mempool _entry_ is not simply the transaction itself, but a more complex data structure that contains:

-   A copy of the transaction;
-   The priority of the transaction, if any, for example based on the fees paid, to facilitate sorting;
-   The timestamp of when the transaction was received;
-   Other metadata according to the specific needs of the blockchain;

---

## The mempool in code

An entry contains the transaction, the fee, and the timestamp of receipt. The fee is the difference between the total of the inputs and the total of the outputs:

```rust
pub struct MempoolEntry {
    pub tx: Transaction,
    pub fee: u64,
    pub timestamp: u128,
}

pub struct Mempool {
    pub entries: HashSet<MempoolEntry>,
}
```

The `get_pending_entries` method returns the entries sorted by descending fee.

---

## Exercise

- Define `MempoolEntry` and `Mempool`, with the methods `add_entry`, `get_pending_entries`, and `remove_transactions_for_block`, limiting the maximum size;
- Add to `Blockchain` the `add_transaction` method, which computes the fee and inserts the transaction into the mempool;
- Remove from the mempool the transactions included in an accepted block;
- Write a test that adds a transaction to the mempool and verifies its presence.

---

## Block creation

Block creation is the process by which a node of the blockchain network (often called a "miner," "signer," or "validator") collects a set of transactions from its own mempool, organizes them into a block, and attempts to add it to the existing blockchain.

---

## Block creation

The process of creating a block differs depending on the consensus algorithm used by the blockchain network. However, the fundamental steps are generally the following:

-   Selection of the transactions
-   Construction of the block
-   Consensus resolution
-   Addition of the block to the blockchain
-   Propagation of the block

---

## Block creation

When a node decides to create a new block, it begins by selecting a list of transactions from its own mempool. The selection of transactions can be based on various criteria, such as the fees paid by users, the size of the transactions, or their priority.

**The criterion for selecting transactions is left to the discretion of the node implementation.**

---

## Block creation

The selection of transactions must also take into account other factors, such as the maximum size allowed for a block, a possible maximum limit on the number of transactions, or other network-specific criteria (for example, the Gas Limit in Ethereum).

---

## Block creation

After selecting the transactions, the node builds the block, including:

-   The list of selected transactions;
-   A reference to the previous block (hash of the previous block);
-   A timestamp indicating the moment the block was created;
-   Other metadata specific to the blockchain network.

---

## Block creation

Depending on the consensus algorithm used, the block may also need to include other information.

-   In the case of _Proof of Work_, the block must include a value called a "nonce," which is used to solve the cryptographic puzzle required to add the block to the blockchain;

-   In the case of _Proof of Stake_ and _Proof of Authority_, the block may need to include a digital signature of the node that created it or of the validator's account.

---

## Block creation

Once the construction of the block is complete, including the information required by the consensus algorithm, the node proceeds to add the block to its own copy of the blockchain and to propagate the new block to the other nodes of the network.

---

## Block creation

At each step of block creation, the node must ensure that all the rules and constraints of the blockchain network are respected, such as the validity of the included transactions, the correctness of the block format, and compliance with the consensus policies.

Creating a valid block does not automatically guarantee that the block will be accepted by the other nodes of the network; those nodes must still verify the validity of the block before adding it to their own copy of the blockchain.

---

## Block creation

Some consensus algorithms also allow the temporary partitioning of the chain, which can lead to situations in which several valid blocks are created at the same time, requiring further mechanisms for resolving forks.

In these cases, nodes must follow specific rules to determine which block to include in their copy of the blockchain, such as choosing the longest chain or the one with the greatest cumulative difficulty.

---

## Open questions

The node stores the chain, the unspent outputs, and the pending transactions. The following remain to be addressed:

- The execution of multiple operations at the same time;
- The rules that establish who produces the next block.
