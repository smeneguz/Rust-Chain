---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 16

Attacks on transactions

---

## A network of strangers

Nodes exchange transactions and blocks and reach the same state. This result, however, assumes that every participant follows the rules.

A node cannot take this for granted: the messages it receives may come from any client, modified to gain an advantage.

A blockchain must work in the presence of hostile participants, and **every node must independently verify everything it receives**.

---

## The method

The code written so far contains several gaps, which can be exploited by anyone who knows how the protocol works.

Each gap is addressed in three steps:

- Carrying out the attack, by modifying one's own client;
- Analyzing the cause;
- Implementing the defense, verified by a test that reproduces the attack.

Attacks are carried out on the shared network, made up of the clients of all participants.

---

## Theft

A node checks that the output referenced by an input exists and has not been spent, but does not establish who has the right to spend it.

It is therefore sufficient to select the outputs of another key and sign the input with one's own:

```rust
for (utxo_ref, utxo) in self.utxo_set.unspent_for(victim) {
    inputs.push(TransactionInput::new(
        utxo_ref.transaction_hash,
        utxo_ref.output_index,
        &thief.public_key,
        &thief.private_key,
    ));
    total += utxo.output.amount;
}
```

---

## Exercise

- Add to your own client a `steal` command that builds a transfer from the outputs of another public key;
- Transfer the funds of another participant to yourself;
- Check the balances on the other nodes of the network.

---

## Output ownership

To authorize spending an output, two conditions must hold: the key of the input must match the recipient of the output, and the signature must correspond to that key.

```rust
pub fn has_authorized_inputs(&self, tx: &Transaction) -> bool {
    tx.inputs
        .iter()
        .all(|input| match self.utxo_set.get_utxo_for_input(input) {
            Ok(utxo) => {
                utxo.output.recipient == input.public_key
                    && input.verify(&input.public_key)
            }
            Err(_) => false,
        })
}
```

---

## Output ownership

The check must be applied in two places, because a transaction can reach the node by two routes:

- In `check_transaction`, for transactions arriving in the mempool;
- In `validate_block`, for transactions contained in received blocks.

Limiting the check to the mempool would leave the second route open: whoever produces a block could insert the transaction into it directly.

---

## Exercise

- Implement `has_authorized_inputs` and apply it in `check_transaction` and `validate_block`;
- Write the tests that verify the rejection of a spend with a key other than the owner's and of a signature produced by another key;
- Repeat the `steal` command and verify that the transaction is rejected.

---

## Overspending

The check on totals takes place on blocks, but not on entry into the mempool. A transaction whose outputs exceed its inputs is therefore accepted and recorded with a zero fee.

The block containing it is rejected and the transaction remains pending: every subsequent block includes it again, and the chain stops advancing.

A single message is therefore sufficient to halt a validator.

---

## Overspending

The defense is to reject the transaction on arrival, in the `add_transaction` method:

```rust
if !totals.is_valid() {
    warn!(
        "Transaction {} discarded because it spends more than its inputs",
        tx_hash
    );
    return false;
}
```

---

## Overflow

Amounts are represented with the `u64` type, whose maximum value is 18,446,744,073,709,551,615. The sum of two outputs can exceed this value:

| Build   | `u64::MAX + 2`                 | Effect                          |
| ------- | ------------------------------ | ------------------------------- |
| Debug   | `panic`                        | The receiving node halts        |
| Release | Restarts from zero and returns 1 | Money is created out of nothing |

In the second mode, a transaction of 1 can generate outputs for an enormous amount.

---

## Overflow

The `try_fold` method accumulates the values and stops at the first `None`, returned by `checked_add` when the sum cannot be represented:

```rust
pub fn get_output_total(&self) -> Option<u64> {
    self.outputs
        .iter()
        .try_fold(0u64, |total, output| total.checked_add(output.amount))
}
```

The same calculation applies to the inputs. The `get_transaction_totals` method returns a new error, `TxValidationError::AmountOverflow`, if either of the two totals cannot be represented.

---

## Exercise

- Send the network a transaction whose outputs exceed its inputs and observe block production;
- Send a transaction with two outputs whose sum exceeds `u64::MAX` and observe the behavior of the other nodes;
- Implement the two defenses and the corresponding tests.

---

## The declared hash

The hash of a transaction travels together with its content, and no node recomputes it.

The hash of a block is computed from the hashes of the transactions and not from their content. By replacing the recipient of an output inside a valid block, the block hash therefore remains correct:

```rust
block.transactions[0].outputs[0].recipient = thief.public_key.clone();
```

---

## The declared hash

The `is_valid` method must recompute the hash from the content:

```rust
pub fn is_valid(&self) -> bool {
    self.hash == Self::create_hash(
            &self.inputs,
            &self.outputs,
            self.coinbase_block_index,
        )
        && self.has_no_duplicate_inputs()
}
```

The `add_transaction` method must also return `false` if the mempool rejects the transaction, instead of ignoring the result of `add_entry`.

---

## Input signatures

The signature of an input covers the reference to the output and the public key, but not the outputs of the transaction.

A node forwarding a transaction can therefore replace its recipient and recompute its hash, while the sender's signature remains valid:

```rust
let mut outputs = transfer.outputs.clone();
outputs[0].recipient = thief.public_key.clone();

let altered = Transaction::new(transfer.inputs, outputs);
```

---

## Input signatures

The signed data must include everything the sender commits to, and therefore also the destination of the funds:

```rust
hasher.update(&output_index.to_le_bytes());
hasher.update(&previous_tx_hash.as_bytes());
hasher.update(&public_key.to_bytes());

for output in outputs {
    hasher.update(&output.amount.to_le_bytes());
    hasher.update(&output.recipient.to_bytes());
}
```

The `TransactionInput::new` and `verify` methods consequently receive the outputs of the transaction.

---

## Input signatures

The `transfer` constructor signs the inputs after defining the outputs:

```rust
pub fn transfer(
    spent: &[(Hash, u32)],
    sender: &KeyPair,
    outputs: Vec<TransactionOutput>,
) -> Self {
    let inputs = spent
        .iter()
        .map(|(hash, index)| {
            TransactionInput::new(
                *hash,
                *index,
                &sender.public_key,
                &sender.private_key,
                &outputs,
            )
        })
        .collect();

    Self::new(inputs, outputs)
}
```

---

## Exercise

- Modify your own client so that it alters the recipient of the transactions it forwards;
- Implement the hash recomputation and the signing of the outputs;
- Modify `create_transfer` so that it collects the references to the outputs to spend, builds the outputs, and uses `Transaction::transfer`;
- Write the tests that verify the rejection of a transaction with a false hash and of a transaction with altered outputs.

---

## Open questions

Every node now rejects transactions that violate the rules. The following remain to be addressed:

- The authenticity of received blocks;
- Compliance with the consensus rules by those who produce blocks;
- The handling of a validator that stops participating in the network.
