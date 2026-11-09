---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 5

Cryptography and transactions

---

## Components of a Blockchain

A blockchain is a system made up of several key components, each with a unique and specific role. The main components of a blockchain include:

-   The cryptographic component
-   Transactions
-   Blocks
-   The blockchain itself
-   Nodes
-   Consensus protocols
-   The peer-to-peer (P2P) network
-   An RPC (Remote Procedure Call) server

---

## Components of a Blockchain

Each of the listed components plays a crucial role in ensuring security, and not only is it in turn made up of sub-components that extend its functionality, but it also requires certain design choices that affect its possible compatibility with other similar blockchain systems.

---

## The cryptographic component

One of the fundamental building blocks of a blockchain is cryptography, which makes it possible to guarantee both the integrity of the data and the authenticity of the transactions.

The cryptographic component of a blockchain is based on two main techniques:

-   Cryptographic hash functions
-   Public-key cryptography

---

## The cryptographic component

Cryptographic hash functions are algorithms that transform an input of any size into an output of fixed size, known as a hash. The main characteristics of cryptographic hash functions include:

-   **Determinism**: the same input always produces the same output.
-   **Speed**: the hash is computed quickly.
-   **Collision resistance**: it is extremely difficult to find two different inputs that produce the same output.
-   **Non-invertibility**: given a hash, it is practically impossible to recover the original input.
-   **Avalanche effect**: a small change in the input produces a significant change in the output.

---

## The cryptographic component

Public-key cryptography, also known as asymmetric cryptography, uses a pair of keys: a private key and a public key, derived from the private key through a one-way mathematical function.

The public key can be shared with anyone, while the private key must be kept secret.

---

## The cryptographic component

Public-key cryptography makes it possible to:

-   **Digitally sign** a message with the private key, allowing anyone to verify the authenticity of the message using the public key;
-   **Encrypt** a message with the public key, ensuring that only the recipient, who holds the corresponding private key, can decrypt it.

A digital signature is not equivalent to encrypting a message with the private key: it is a distinct operation, which produces a value that can be verified with the public key.

---

## The cryptographic component

In a blockchain, cryptography is used mainly for:

-   **Authenticating transactions**: each transaction is digitally signed with the sender's private key, allowing anyone to verify its authenticity using the sender's public key;
-   **Verifying data integrity**: cryptographic hash functions are used to create a unique digital fingerprint for each block and transaction, ensuring that any change to the data inside the block is easily detectable.
-   **Cryptographic structures**: data structures such as Merkle Trees, which use hash functions to guarantee the integrity and efficient verification of the transactions within a block.

---

## The cryptographic component

Cryptography is also used at the network level to establish secure connections between the nodes of the blockchain network, ensuring that communications are protected from interception and tampering.

This mechanism is, however, _separate_ from the cryptography used for the transactions and the data within the blockchain, and often uses different protocols and algorithms.

---

## The cryptographic component

The choice of cryptographic primitives to use in a blockchain is a crucial decision and must take into account several factors, including:

-   **Security**: the robustness of the cryptographic algorithms against known attacks and potential future vulnerabilities;
-   **Performance**: the computational efficiency of the algorithms, which can affect transaction processing speed and network scalability;
-   **Standardization**: the adoption of algorithms that are widely recognized and accepted by the cryptographic community;
-   **Longevity**: the predicted duration of the algorithms' security over time, considering the evolution of computing capabilities and attack techniques;

---

## The cryptographic component

Hashing algorithms commonly used in blockchains include:

-   **SHA-256**: used in Bitcoin and many other blockchains, known for its security and robustness;
-   **Keccak-256**: used in Ethereum, a variant of the SHA-3 family;

In the post-quantum field, new hash functions resistant to quantum attacks are being explored, such as **KangarooTwelve** (K12), which offers a good combination of security and performance but is very young and not yet widely adopted.

---

## The cryptographic component

The choice of cryptographic hashing algorithm has a significant impact, and even for nodes that implement the same consensus protocol, the use of different algorithms can lead to incompatibilities between networks.

It is also important to remember that although post-quantum algorithms exist, the hashing algorithms commonly used today, such as SHA-256 and Keccak-256, are considered reasonably secure against quantum attacks: known attacks such as Grover's algorithm offer only a quadratic improvement in the search for preimages, which means that the security of these algorithms remains robust even in the presence of quantum computers.

---

## The project

The project is a Cargo workspace containing the `chaincore` library, where the blockchain logic resides:

```bash
cargo new --lib chaincore
```

```toml
[workspace]
resolver = "2"
members = ["chaincore"]
```

The first element to implement is the hash function, which is used by all the other components.

---

## An interchangeable hash algorithm

The choice of algorithm is a design decision, which may change over time. The rest of the code must therefore depend on a common interface:

```rust
pub trait CryptoHasher {
    type Hasher;
    type Hash: CryptoHash;

    fn init(&mut self);
    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Hash;
}
```

The `update` method can be called multiple times, and `finalize` returns the hash of the data received.

---

## The result of the hash

The `CryptoHash` trait describes the value produced. The `zero` method returns a conventional hash, useful for example as the reference of the first block:

```rust
pub trait CryptoHash: Sized {
    type Output: AsRef<[u8]> + Into<Vec<u8>>;

    fn zero() -> Self;
    fn as_bytes(&self) -> &[u8];
    fn from_bytes(bytes: &[u8]) -> Option<Self>;
    fn to_bytes(&self) -> Self::Output;
}
```

---

## The choice of algorithm

Cargo **features** make it possible to select the algorithm at compile time, and an alias makes the resulting type available to the rest of the code:

```rust
#[cfg(feature = "sha3")]
pub use sha3_hasher::Sha3Hasher as ActiveCryptoHasher;
```

```rust
pub type Hash = <ActiveCryptoHasher as crypto_hasher::CryptoHasher>::Hash;
```

---

## Exercise

- Create the workspace and the `chaincore` library;
- Define the `CryptoHasher` and `CryptoHash` traits;
- Implement them for SHA3-256, using the `sha3` library and giving the type a `new` constructor;
- Write a test that verifies that the same input always produces the same hash, and that different inputs produce different hashes.

---

## Keys and signatures

The signature algorithm must also be replaceable. The `CryptoBackend` trait groups the necessary operations, and its associated types describe their data:

```rust
pub trait CryptoBackend {
    type PublicKey: CryptoKey;
    type PrivateKey: CryptoKey;
    type Signature: CryptoSignature;
    type KeyPair;

    fn get_name() -> String;
    fn generate_keypair() -> Self::KeyPair;
    fn sign(message: &[u8], private_key: &Self::PrivateKey) -> Self::Signature;
    fn verify(
        message: &[u8],
        signature: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> bool;
}
```

---

## Exercise

- Define the `CryptoBackend`, `CryptoKey`, and `CryptoSignature` traits;
- Implement them for Ed25519, using the `ed25519-dalek` library;
- Define the aliases `PublicKey`, `PrivateKey`, `Signature`, and `KeyPair`, similarly to `Hash`;
- Write a test that signs a message and verifies the signature, and a test that verifies the rejection of a message different from the one signed.

---

## Transactions

In a blockchain, transactions are _messages_ sent between the nodes of the network to _change the state_ of the system.

In classic blockchains such as Bitcoin, a transaction represents the transfer of a certain amount of cryptocurrency from one address to another.

In other blockchains, such as Ethereum, transactions can also include more complex operations, such as the execution of functions on Smart Contracts.

---

## Transactions

A transaction normally contains three fundamental elements: the address of the **sender**, the address of the **recipient**, and a **digital signature** that guarantees the authenticity of the transaction.

Depending on the type and architecture of the blockchain, a transaction can also include other fields, such as a nonce, a data field, etc.

---

## Private keys, public keys, and addresses

In a blockchain, each user has a pair of cryptographic keys: a **private key** and a **public key**.

The **private key** is used to digitally sign transactions, ensuring that only the owner of the key can authorize the transfer of funds or the execution of operations.

The **public key** is derived from the private key through a one-way mathematical function and is used as the user's identifier within the network, sometimes in the form of an **address**.

An **address** is a shorter and more readable version of the public key, derived from it through hashing and encoding.

---

## State management models

One of the most important architectural choices in a blockchain concerns the model for managing state and transactions.

The two most common models are:

-   The **UTXO** (Unspent Transaction Output) model;
-   The **Account** model.

---

## State management models

The UTXO model requires each transaction to consist of a number of _inputs_ and a number of _outputs_.

An _input_ is a reference to an output of a previous transaction, while an _output_ represents the amount transferred to a given address.

In this model, the state of the blockchain is represented by the set of unspent outputs (UTXOs), that is, the transaction outputs that have not yet been used as inputs in other transactions.

This model is used by Bitcoin, Cardano, and many other cryptocurrencies.

---

## State management models

The Account model, on the other hand, requires each user to have an _account_ associated with an address, which keeps track of the balance and the transactions carried out.

Each transaction directly changes the balances of the sender's and the recipient's accounts, and the nodes of the network are responsible for keeping the state of the accounts up to date.

This model is used by Ethereum, BNB Smart Chain, and many other smart contract platforms.

---

## State management model

Both models have advantages and disadvantages, and choosing a model therefore requires careful evaluation of the resulting trade-offs.

---

## State management model

| Feature             | UTXO                                                    | Account-Based                                |
| ------------------- | ------------------------------------------------------- | -------------------------------------------- |
| **Auditability**    | Precise traceability                                    | More compact, less detailed state            |
| **Parallelism**     | Independent transactions, can be validated in parallel  | Conflicts if two txs use the same account    |
| **Privacy**         | Funds can be split across multiple addresses            | All operations visible on one account        |
| **Smart contracts** | Difficult to implement                                  | Natural and flexible                         |

---

## Transactions

To implement transactions in a blockchain, it is therefore necessary to:

-   Choose a state management model (UTXO or Account-Based);
-   Define the structure of the transaction, including the necessary fields such as sender, recipient, amount, digital signature, etc.;
-   Choose the cryptographic functions for the digital signature and for verifying transactions;
-   Implement the transaction validation logic, ensuring that transactions comply with the protocol rules;
-   Implement mechanisms to prevent double spending and guarantee the integrity of transactions.

---

## The outputs of a transaction

The implementation adopts the UTXO model. An output indicates the recipient and the amount:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionOutput {
    pub recipient: PublicKey,
    pub amount: u64,
}
```

---

## The inputs of a transaction

An input identifies the output to be spent, through the hash of the transaction that created it and its position, and carries the public key and the signature of the spender:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionInput {
    pub previous_tx_hash: Hash,
    pub output_index: u32,
    pub signature: Signature,
    pub public_key: PublicKey,
}
```

---

## The signature of an input

```rust
pub fn new(
    tx_hash: Hash,
    output_index: u32,
    public_key: &PublicKey,
    private_key: &PrivateKey,
) -> Self {
    let hash = Self::create_hash(output_index, tx_hash, &public_key);
    let signature = ActiveCryptoBackend::sign(&hash.as_bytes(), &private_key);

    TransactionInput {
        previous_tx_hash: tx_hash,
        output_index,
        public_key: public_key.clone(),
        signature,
    }
}
```

---

## The transaction

A transaction groups inputs and outputs, and is identified by a hash computed over its content. A transaction with no inputs is called a **coinbase**, and creates new amounts:

```rust
pub struct Transaction {
    pub hash: Hash,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
}

pub fn is_coinbase_tx(&self) -> bool {
    return self.inputs.len() == 0;
}
```

---

## Exercise

- Define `TransactionOutput`, `TransactionInput`, and `Transaction`;
- Implement `TransactionInput::new`, the `verify` method, and `Transaction::new`, which computes the hash from the inputs and outputs;
- Write a test that creates a coinbase and a transaction spending its output, verifying the signature of the input.

---

## Open questions

The project has hash functions, digital signatures, and transactions. The following remain to be addressed:

- The grouping of transactions into blocks;
- The linking of blocks into a chain;
- The handling of transactions waiting to be included.
