---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 11

The balance, transfers and the console

---

## Spending funds

The node produces blocks at a regular rate, but has no way of receiving transactions: the blocks produced are therefore empty.

To use the blockchain it is necessary to:

- Know the funds available to a public key;
- Build and sign a transaction that transfers them;
- Send the transaction to the running node;
- Establish compensation for whoever includes it in a block.

---

## The UTXO model

In the **UTXO** (Unspent Transaction Output) model the blockchain does not record the balance of each participant. The state is represented by the set of outputs not yet spent.

A transaction consumes some existing outputs, called the **inputs** of the transaction, and creates new ones. An output can be spent only once, and always in full.

---

## Outputs

An output must indicate to whom an amount belongs and how much it is. The public key of the recipient is sufficient to identify the owner:

```rust
pub struct TransactionOutput {
    pub recipient: PublicKey,
    pub amount: u64,
}
```

---

## Inputs

An input must identify the output to spend and prove the right to do so. The reference consists of the hash of the transaction that created the output and its position within it, while the public key and the signature identify who is spending:

```rust
pub struct TransactionInput {
    pub previous_tx_hash: Hash,
    pub output_index: u32,
    pub signature: Signature,
    pub public_key: PublicKey,
}
```

---

## The transaction

A transaction groups inputs and outputs, and is identified by a hash computed over its content:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
}
```

The `TransactionInput::new` method receives the transaction hash and the position of the output, the public key and the private key, and produces the signed input. The `Transaction::new` method computes the transaction hash from inputs and outputs.

---

## The set of outputs

To establish whether an output can be spent, the node must be able to find it from the reference contained in an input, and must know whether it has already been spent:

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

## The balance

The balance of a public key is not stored: it is obtained by summing the amounts of its unspent outputs.

The first step consists of filtering the set of outputs by owner. The method also returns the references, which are needed to spend the outputs found:

```rust
pub fn unspent_for(&self, owner: &PublicKey) -> Vec<(&UtxoRef, &Utxo)> {
    self.utxos
        .iter()
        .filter(|(_, utxo)| !utxo.is_spent() && utxo.output.recipient == *owner)
        .collect()
}
```

---

## The balance

The `Blockchain` struct owns the set of outputs, and can therefore compute the balance of a key:

```rust
pub fn get_balance(&self, owner: &PublicKey) -> u64 {
    self.utxo_set
        .unspent_for(owner)
        .iter()
        .map(|(_, utxo)| utxo.output.amount)
        .sum()
}
```

---

## Exercise

- Implement `UtxoSet::unspent_for` and `Blockchain::get_balance`;
- Write a test that creates a chain with an output of 100 assigned to a key, adds a block that spends it by sending 30 to a second key and 70 to the first, and verifies the balances of the two keys before and after the block.

---

## The change

Since an output is spent in full, the input amount rarely matches the amount to transfer. The excess returns to the sender through an additional output, called **change**.

| Item                               | Amount  |
| ---------------------------------- | ------- |
| Input: owned output                | 100     |
| Output: recipient                  | 30      |
| Output: change to the sender       | 65      |
| Difference between inputs and outputs | 5    |

---

## The fee

The difference between the total of the inputs and the total of the outputs constitutes the transaction **fee**.

The fee is not a field of the transaction: it is derived from the amounts, and the node computes it when the transaction enters the mempool, then records it in the corresponding `MempoolEntry`.

A higher fee makes the transaction more attractive, since mempool entries are selected by descending fee.

---

## The transfer

The `create_transfer` method builds the transaction from the unspent outputs of the sender. The amount to cover includes the fee.

Outputs are added to the inputs until their total reaches the requested amount:

```rust
let required = amount.checked_add(fee)?;
let mut inputs = Vec::new();
let mut total = 0;

for (utxo_ref, utxo) in self.utxo_set.unspent_for(&sender.public_key) {
    if total >= required {
        break;
    }

    // ...
}
```

---

## The transfer

Each selected output becomes an input signed with the private key of the sender:

```rust
inputs.push(TransactionInput::new(
    utxo_ref.transaction_hash,
    utxo_ref.output_index,
    &sender.public_key,
    &sender.private_key,
));
total += utxo.output.amount;
```

The method returns an `Option<Transaction>`: the value `None` indicates that the transfer cannot be built. The `checked_add` method returns `None` if the sum cannot be represented, and the `?` operator propagates that value.

---

## The transfer

If the funds are not sufficient or the total amount is zero, no transaction is created:

```rust
if required == 0 || total < required {
    return None;
}
```

---

## The transfer

Otherwise, the output for the recipient is created and, if the inputs exceed the requested amount, the output for the change:

```rust
let mut outputs = vec![TransactionOutput {
    recipient: recipient.clone(),
    amount,
}];

if total > required {
    outputs.push(TransactionOutput {
        recipient: sender.public_key.clone(),
        amount: total - required,
    });
}

Some(Transaction::new(inputs, outputs))
```

---

## Exercise

Implement the `create_transfer` method of `Blockchain`:

```rust
pub fn create_transfer(
    &self,
    sender: &KeyPair,
    recipient: &PublicKey,
    amount: u64,
    fee: u64,
) -> Option<Transaction>
```

Write the tests that verify the case with change, the case in which the inputs exactly match the requested amount and the case in which the funds are not sufficient.

---

## Reaching the node

The node is not yet able to communicate with other processes, and the only channel available is the terminal in which it runs.

After the consensus starts, the main thread of the `run` command remains idle: it can therefore be devoted to reading **standard input**, turning the terminal into a node console.

---

## The shared state

The console and the consensus thread must operate on the same blockchain. The `Arc<Mutex<Blockchain>>` type makes it possible to share it: `Arc` allows multiple threads to own the data, and `Mutex` guarantees that only one thread at a time accesses it.

The consensus receives a copy of the reference, also in the Proof of Authority branch, while the key pair is cloned to remain available to the console:

```rust
ConsensusSettings::Dummy { wait } => consensus.start_consensus(
    DummyConsensus::new(key_pair.clone(), Duration::from_millis(wait)),
    Arc::clone(&blockchain),
),
```

---

## Reading the commands

The `lines` method, provided by the `std::io::BufRead` trait, returns the lines typed. At the end of the `start` function of the `run` command, each line is passed to `execute` and the result is shown on the terminal:

```rust
for line in io::stdin().lock().lines() {
    match line {
        Ok(line) => println!("{}", console::execute(&line, &blockchain, &key_pair)),
        Err(error) => println!("Invalid input: {}", error),
    }
}

loop {
    thread::park();
}
```

The loop ends when standard input is closed, for example if the node is run in the background. In that case `thread::park` keeps the process active.

---

## Parsing the commands

The `execute` function splits the line into words and converts any error into a message. The `USAGE` constant contains the text listing the commands. Its logic can be verified with a test, without starting the node:

```rust
pub fn execute(
    line: &str,
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();

    match dispatch(&words, blockchain, identity) {
        Ok(response) => response,
        Err(error) => format!("Error: {}", error),
    }
}
```

---

## Parsing the commands

The `match` construct can compare the content of a slice through **slice patterns**, which check the number of elements and assign a name to each of them:

```rust
fn dispatch(
    words: &[&str],
    blockchain: &Mutex<Blockchain>,
    identity: &KeyPair,
) -> Result<String, Box<dyn Error>> {
    match words {
        ["balance"] => Ok(balance(blockchain, &identity.public_key)),
        ["balance", address] => {
            Ok(balance(blockchain, &parse_public_key(address)?))
        }
        _ => Ok(String::from(USAGE)),
    }
}
```

---

## The balance command

The `lock` method acquires exclusive access to the blockchain. Access is released at the end of the expression, so as not to slow down the consensus thread:

```rust
fn balance(blockchain: &Mutex<Blockchain>, owner: &PublicKey) -> String {
    blockchain.lock().unwrap().get_balance(owner).to_string()
}
```

---

## Exercise

- Create the `console` module of the `run` command, in the `commands/run/console.rs` file, and implement the `execute`, `dispatch` and `balance` functions;
- Modify the `run` command so that it reads commands from standard input;
- Write the tests that verify the balance of the node, the balance of another key, specified in hexadecimal, and the message shown for an unknown command;
- Set a positive amount for the key of the node in the genesis file, start the node and type the `balance` command.

---

## Open questions

The node is now able to show balances and to build a transfer. Still to be addressed:

- Sending transfers from the node console;
- The remuneration of those who produce blocks.
