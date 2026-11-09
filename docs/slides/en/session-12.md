---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 12

Sending transactions and remunerating validators

---

## Sending a transaction

The node console makes it possible to check balances, and the blockchain is able to build a signed transfer.

What remains is to add the command that sends the transfer to the mempool, and to establish compensation for whoever includes it in a block.

---

## The send command

The `send <public key> <amount> <fee>` command adds a new form to the `match`. The `send` function receives the blockchain, the node identity, the key of the recipient and the two amounts as `u64`, and returns a string. The `parse` method converts the words into numbers, and the `?` operator turns an invalid value into an error:

```rust
["send", recipient, amount, fee] => Ok(send(
    blockchain,
    identity,
    &parse_public_key(recipient)?,
    amount.parse()?,
    fee.parse()?,
)),
```

---

## The send command

The transaction is built with the node identity and added to the mempool, from which the consensus will select it for the next block:

```rust
let mut blockchain = blockchain.lock().unwrap();

let Some(transaction) =
    blockchain.create_transfer(identity, recipient, amount, fee)
else {
    return String::from("Unable to create the transfer: insufficient funds");
};

let hash = transaction.print_hash();

if !blockchain.add_transaction(transaction) {
    return format!("Transaction {} rejected", hash);
}

format!("Transaction {} added to the mempool", hash)
```

---

## Exercise

- Implement the `send` command, update the `USAGE` text and write the tests that verify the addition to the mempool, the message shown for insufficient funds and the one shown for an invalid amount;
- Set a positive amount for the key of the node in the genesis file;
- Generate a second key pair, start the node and transfer some funds to its public key, specified without quotation marks;
- Wait for the next block and check the balances of the two keys.

---

## Exercise

Set the block time to a few seconds, to have time to type the commands. Restart the node, so as to have a single output, and send two transfers of different amounts before the next block is produced.

Run the node with `RUST_LOG=info`, and observe the balances and the height of the chain. What happens to the subsequent blocks?

---

## Two spends of the same output

An output remains unspent until a block consumes it. The second transfer therefore selects the same output as the first: the two transactions, taken individually, are correct and the mempool accepts both.

However, the block containing them is rejected, because the same output appears twice among the inputs.

---

## Two spends of the same output

The transactions remain in the mempool, and the validator builds the next block with the same content, which is in turn rejected. The chain no longer advances.

The same effect is obtained by sending the same transaction twice.

The mempool must therefore accept **only one pending transaction for each output**: the first one received is kept and subsequent ones are rejected.

---

## Reserved outputs

The `is_output_reserved` method of `Mempool` establishes whether an output is used by a pending transaction:

```rust
pub fn is_output_reserved(&self, input: &TransactionInput) -> bool {
    let output = UtxoRef::from_input(input);

    self.entries
        .iter()
        .flat_map(|entry| &entry.tx.inputs)
        .any(|pending| UtxoRef::from_input(pending) == output)
}
```

The `flat_map` method merges the inputs of all pending transactions into a single sequence.

---

## Reserved outputs

The check is added to the `add_transaction` method of `Blockchain`, after the call to `check_transaction`:

```rust
if tx
    .inputs
    .iter()
    .any(|input| self.mempool.is_output_reserved(input))
{
    return false;
}
```

The check cannot be part of `check_transaction`, which also applies to transactions already in the mempool: each one would conflict with itself.

---

## Exercise

- Implement `is_output_reserved` and the check in `add_transaction`;
- Write the tests that verify the rejection of a second transaction on the same output and of a transaction received twice;
- Send the two transfers again and verify that the second is rejected and that the chain continues to advance.

---

## Discussion

Validators use resources to keep their node active and produce blocks.

- What are the possible sources of compensation?
- Should the compensation increase the amount of funds in circulation?
- What changes between a network of known validators and an open network, in which producing blocks has a high cost?

---

## Remuneration

The compensation of whoever produces a block can come from two sources:

| Source            | Origin of the funds                     | Effect on the amount in circulation |
| ----------------- | --------------------------------------- | ----------------------------------- |
| **Block reward**  | Created with the block                  | Increases with every block          |
| **Fees**          | Paid by those who send the transactions | Unchanged                           |

The block reward serves to repay a high cost and to attract participants in an open network.

---

## Remuneration

In Proof of Authority the validators are known and producing a block does not entail a significant computational cost. A block reward is therefore not necessary to attract participants.

The implementation remunerates validators only with the **fees** of the transactions included in the block. The amount of funds in circulation therefore remains the one established by the genesis file.

---

## Paying the fees

Fees are assigned through a **coinbase** transaction, that is, a transaction without inputs, placed first in the block, whose only output goes to the validator.

A block without fees contains no coinbase, to avoid creating outputs with a zero amount.

---

## Paying the fees

The `create_block` method of Proof of Authority receives the mempool entries, each with its own fee:

```rust
let fees: u64 = mempool_entries.iter().map(|entry| entry.fee).sum();
let mut transactions = Vec::new();

if fees > 0 {
    transactions.push(Transaction::new(
        vec![],
        vec![TransactionOutput {
            recipient: signer.public_key.clone(),
            amount: fees,
        }],
    ));
}

transactions.extend(mempool_entries.into_iter().map(|entry| entry.tx));
```

---

## Exercise

- Modify `create_block` of Proof of Authority so that it pays the fees to the validator;
- Write a test that includes a transfer in a block and verifies the balances of sender, recipient and validator;
- Start a validator node and transfer some funds to another key with a fee.

The node is both the sender and the validator: what variation in the balance is expected?

---

## Exercise

With a single validator, execute two transfers with the same fee, waiting for one block after each of them.

Compare the final balance of the node with the expected value. Where did the difference go? The log produced with `RUST_LOG=debug` may provide a clue.

---

## Identical coinbases

The hash of a transaction depends on its inputs and outputs. A coinbase has no inputs: if the same validator receives the same sum twice, the two coinbases have the same hash.

The outputs of the two transactions therefore have the same reference, composed of hash and position. The set of outputs keeps the first and ignores the second, and the payment is lost.

---

## Identical coinbases

The problem also occurred in Bitcoin, where in 2010 two pairs of blocks contained identical coinbases. The **BIP 34** proposal made it mandatory to include the block height in the coinbase.

The same principle can be applied by adding a field to the transaction, set only for coinbases and included in the hash computation:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub coinbase_block_index: Option<u32>,
}
```

---

## One coinbase per block

The `create_hash` method receives the new value as its last parameter, and adds it to the data over which the hash is computed, after the outputs:

```rust
if let Some(block_index) = coinbase_block_index {
    hasher.update(&block_index.to_le_bytes());
}
```

---

## One coinbase per block

A new constructor creates the coinbase of a given block:

```rust
pub fn coinbase(block_index: u32, outputs: Vec<TransactionOutput>) -> Self {
    let inputs = vec![];

    Transaction {
        hash: Self::create_hash(&inputs, &outputs, Some(block_index)),
        inputs,
        outputs,
        coinbase_block_index: Some(block_index),
    }
}
```

---

## One coinbase per block

The `create_block` method uses the new constructor, passing it the height of the block being created:

```rust
transactions.push(Transaction::coinbase(
    index,
    vec![TransactionOutput {
        recipient: signer.public_key.clone(),
        amount: fees,
    }],
));
```

---

## Exercise

- Add the `coinbase_block_index` field, the `Transaction::coinbase` constructor, the initialization of the field in `Transaction::new` and its use in `create_block`;
- Write a test that verifies that two coinbases with the same outputs and different blocks have different hashes;
- Write a test that pays the same validator twice with the same fee and verifies its balance.

---

## Open questions

The node is now able to receive transactions, include them in blocks and remunerate those who produce them. Still to be addressed:

- Preserving the chain when the node is stopped;
- Communication between nodes, necessary for sharing transactions and blocks;
- Verifying that turns are respected in the blocks produced.
