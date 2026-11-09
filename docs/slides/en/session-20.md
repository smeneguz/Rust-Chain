---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 20

Merkle trees and the light client

---

## A node that cannot download everything

A full node downloads and verifies every block. An application on a phone, which only needs to know whether a payment has been confirmed, does not have the resources to do so.

Asking a peer whether the payment exists is not sufficient, because the peer could lie. The client needs a **proof** that it can check on its own, by downloading little data.

---

## The limit of the list hash

The hash of a block covers the hashes of all its transactions. To prove that a transaction is part of the block, the entire list must therefore be sent, so that the client can recompute the result.

| Transactions in the block | Data to send |
| ------------------------- | ------------ |
| 16                        | 512 bytes    |
| 1024                      | 32 KB        |

A size proportional to the number of transactions is precisely what the client wants to avoid.

---

## The Merkle tree

A **Merkle tree** reduces a list of hashes to a single one, called the **root**, by hashing pairs of nodes at each level:

```
               root
             /      \
          H12        H34
         /   \      /   \
        T1   T2    T3   T4
```

To prove that `T3` belongs to the tree, it is sufficient to provide `T4` and `H12`: the verifier recomputes the path and compares the result with the root. About log₂(n) hashes are needed: 10 for a block of 1024 transactions, or 320 bytes.

---

## Who needs the tree

A full node can do without it: it reads all the transactions, and the list hash guarantees it the same integrity.

The tree offers a single capability that a list cannot offer: the compact **inclusion proof**. Other frequently cited advantages, such as avoiding recomputing the transactions at each mining attempt, can be obtained with any fixed-size hash.

The tree therefore makes sense when there is a client that does not download whole blocks.

---

## Computing the root

At a level with an odd number of nodes, the last one is paired with itself:

```rust
pub fn merkle_root(leaves: &[Hash]) -> Hash {
    if leaves.is_empty() {
        return Hash::zero();
    }

    let mut level = leaves.to_vec();

    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| hash_pair(&pair[0], pair.last().unwrap()))
            .collect();
    }

    level[0]
}
```

---

## Exercise

- Implement `hash_pair` and `merkle_root` in `block/merkle.rs`;
- Write the tests that verify that the root depends on every leaf and on their order;
- Compute the root of the lists `[a, b, c]` and `[a, b, c, c]`, and compare the results;
- Compute the root of `[a, b]`, and the root of the list whose only element is the previous result: what can be observed?

---

## Two lists, one root

Pairing the last node with itself gives `[a, b, c]` and `[a, b, c, c]` the same root. Two blocks with different content would have the same hash.

In Bitcoin the problem is known as **CVE-2012-2459**: a node could receive the variant with the repeated transaction, discard it as invalid, and later reject the correct version, believing it already examined.

A node without a sibling must therefore move up a level unchanged.

---

## Leaves and inner nodes

Without any distinction between levels, the hash of an inner node can be presented as if it were a leaf.

For this reason, leaves and inner nodes are computed with different prefixes:

```rust
const LEAF_PREFIX: u8 = 0;
const NODE_PREFIX: u8 = 1;

fn next_level(level: &[Hash]) -> Vec<Hash> {
    level
        .chunks(2)
        .map(|pair| match pair {
            [left, right] => hash_node(left, right),
            _ => pair[0],
        })
        .collect()
}
```

---

## Exercise

- Implement `hash_leaf` and `hash_node`, with the prefix before the data, and `next_level`, and use them in `merkle_root`, applying `hash_leaf` to each leaf;
- Write the tests that verify that the lists of the previous exercise now have different roots.

---

## The root in the block

The block hash now covers the root, instead of the list of transactions:

```rust
hasher.update(&metadata.hash().as_bytes());
hasher.update(&transactions_root.as_bytes());
```

```rust
pub fn compute_transactions_root(transactions: &[Transaction]) -> Hash {
    let hashes: Vec<Hash> = transactions.iter().map(|tx| tx.hash).collect();

    merkle_root(&hashes)
}
```

A miner's candidate computes the root only once, and each nonce attempt requires work independent of the number of transactions.

---

## Changing the rules

This change alters the hash of every block. Existing chains and `chain.jsonl` files are no longer valid, and an updated node cannot communicate with one that has not been updated.

A rule change that is not backward compatible, causing those who do not update to diverge, is called a **hard fork** and requires the agreement of all participants.

---

## The inclusion proof

A proof lists, from the bottom up, the sibling of the computed node and the side on which it lies:

```rust
pub struct ProofStep {
    #[serde(with = "hex_hash")]
    pub sibling: Hash,
    pub sibling_is_left: bool,
}

pub struct MerkleProof {
    pub steps: Vec<ProofStep>,
}
```

The side is necessary because the hash of two nodes depends on their order.

---

## Generating the proof

The position of the sibling is obtained by inverting the least significant bit. A node without a sibling adds no step:

```rust
while level.len() > 1 {
    let sibling_position = position ^ 1;

    if let Some(sibling) = level.get(sibling_position) {
        steps.push(ProofStep {
            sibling: *sibling,
            sibling_is_left: sibling_position < position,
        });
    }

    level = next_level(&level);
    position /= 2;
}
```

---

## Verifying the proof

Verification reconstructs the path and requires no information about the rest of the tree:

```rust
pub fn verify_merkle_proof(
    root: &Hash,
    leaf: &Hash,
    proof: &MerkleProof,
) -> bool {
    let computed = proof.steps.iter().fold(hash_leaf(leaf), |current, step| {
        if step.sibling_is_left {
            hash_node(&step.sibling, &current)
        } else {
            hash_node(&current, &step.sibling)
        }
    });

    computed == *root
}
```

---

## Exercise

- Modify the block hash so that it uses the root, and keep it in a `transactions_root` field of the candidate;
- Implement `merkle_proof` and `verify_merkle_proof`;
- Write a test that verifies the proof of every leaf, for all lists from 1 to 33 elements;
- Write a test that verifies the rejection of a foreign leaf.

---

## Headers

A light client keeps blocks without their transactions, in the form of fixed-size **headers**:

```rust
pub struct BlockHeader {
    pub index: u32,
    pub hash: Hash,
    pub previous_block_hash: Hash,
    pub transactions_root: Hash,
    pub timestamp: u128,
    pub author: PublicKey,
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

The `is_valid` method checks the hash, the declared work, and the signature, without needing the transactions. For brevity, the `serde` attributes are omitted.

---

## Verifying a payment

The client starts from the hash of the genesis block, the only data it trusts, and checks that every header is valid and linked to the previous one, including the genesis header, which ties the root to its hash:

```rust
fn is_linked_chain(genesis_hash: &Hash, headers: &[BlockHeader]) -> bool {
    let Some(genesis) = headers.first() else {
        return false;
    };

    genesis.hash == *genesis_hash
        && genesis.is_valid()
        && headers.windows(2).all(|pair| {
            pair[1].previous_block_hash == pair[0].hash
                && pair[1].index == pair[0].index + 1
                && pair[1].is_valid()
        })
}
```

---

## Verifying a payment

The proof is finally compared with the root of the indicated header. The number of confirmations is the distance from the last block. `PaymentStatus` also provides `NotFound` and `NoPeers`:

```rust
let Some(header) = response.headers.get(inclusion.block_index as usize) else {
    return PaymentStatus::InvalidProof;
};

if !verify_merkle_proof(
    &header.transactions_root,
    transaction_hash,
    &inclusion.proof,
) {
    return PaymentStatus::InvalidProof;
}

PaymentStatus::Confirmed {
    confirmations: response.headers.len() as u32 - 1 - inclusion.block_index,
}
```

---

## The request to the peer

A new request-response protocol carries the request, which identifies the transaction, and the response, which contains the headers and the proof.

The console and consensus use blocking code: the `verify` command sends the request to the network through a channel, which the node checks along with announcements, and waits for the result on a second channel:

```rust
pub struct PaymentQuery {
    pub transaction_hash: Hash,
    pub reply: Sender<PaymentStatus>,
}
```

---

## Exercise

- Define `BlockHeader` in `block/block_header.rs`, `Block::header`, and `Blockchain::get_headers`, which returns all headers;
- Implement `create_payment_proof` and `verify_payment`, with the tests that verify a payment and the rejection of a proof for another transaction and of a chain with a missing header;
- Add the `/rustchain/payment-proof/1` protocol and the `verify <hash>` command, associating responses with requests through a map indexed by `OutboundRequestId` and responding `NoPeers` when there are no peers;
- In Proof of Work, execute a transfer on one node and verify it from a node with `"mining": false`.

---

## The limits of the light client

The proof shows that a transaction is included in a block of a chain with a certain amount of work, but the client cannot ascertain that the transactions are valid: it relies on the majority of the work following the rules.

A peer can also conceal the best chain and provide a shorter one. A real client queries multiple peers and compares the work of the chains received.

---

## Final lab

The network is made up of the clients of all participants, with a shared genesis file:

- Start the nodes in Proof of Work, with a difficulty suited to the number of participants;
- Execute transfers between participants and verify their inclusion with the `verify` command;
- Stop and restart some nodes during the activity;
- Split the network into two groups, let them work separately, and reconnect them;
- Repeat the attacks already studied and record which ones are rejected by each client.

---

## Open questions

The blockchain that has been built is complete in its basic mechanisms. The following remain outside the path covered:

- Proof of Stake and the other consensus algorithms;
- The account model and smart contracts;
- Automatic peer discovery on the network;
- A light client that queries multiple peers and stores headers.

---

## The path covered

| Topic     | Result                                                  |
| --------- | ------------------------------------------------------- |
| Structure | Blocks, transactions, unspent outputs, mempool          |
| Consensus | Dummy, PoA, PoW, and chain selection                    |
| Node      | Identity, genesis, console, persistence                 |
| Network   | Propagation and synchronization with libp2p             |
| Security  | Verification of transactions, blocks, and consensus rules |
| Client    | Merkle trees and payment verification                   |
