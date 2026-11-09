---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 13

Persistence

---

## A node without memory

The chain, the unspent outputs, and the mempool reside in the memory of the process. When the node is stopped, everything that has happened since genesis is lost.

On restart, the executed transfers have disappeared and the chain starts again from the first block.

---

## Exercise

Start the node and execute a transfer. Wait for the next block and check the balances.

Stop the node, restart it, and check the balances again: what happens?

---

## What to keep

Not all node data has the same importance:

| Data             | Origin                                | To be kept    |
| ---------------- | ------------------------------------- | ------------- |
| Blocks           | Produced and not recomputable         | Yes           |
| Unspent outputs  | Obtained by reapplying the blocks     | No            |
| Balances         | Obtained from the unspent outputs     | No            |
| Mempool          | Pending, temporary transactions       | No            |

Blocks are the only **source of truth**. Keeping the derived data as well would introduce the risk that the two stores no longer agree.

---

## Conversion to text

To be written to disk, a block must be converted into a sequence of bytes from which it can be rebuilt. This operation is called **serialization**.

The implementation uses **JSON**, a readable text format available in every language, through the `serde` and `serde_json` libraries:

```bash
cargo add -p chaincore serde --features derive
cargo add -p chaincore serde_json
```

Hashes, public keys, and signatures are represented as hexadecimal strings.

---

## Conversion to text

```json
{
	"hash": "6adab62e...",
	"inputs": [
		{
			"previous_tx_hash": "0a007951...",
			"output_index": 0,
			"signature": "c841bb45...",
			"public_key": "8693115e..."
		}
	],
	"outputs": [
		{ "recipient": "cdcdcdcd...", "amount": 30 }
	],
	"coinbase_block_index": null
}
```

---

## Serialization

The `serde` library generates the conversion code through the `Serialize` and `Deserialize` macros. Fields of type `Hash`, `PublicKey`, and `Signature`, however, require a specific representation, indicated with the `serde(with)` attribute:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TransactionOutput {
    #[serde(with = "hex_public_key")]
    pub recipient: PublicKey,
    pub amount: u64,
}
```

The attribute indicates the module containing the `serialize` and `deserialize` functions to use for that field. The modules are defined in `crypto/serialization.rs`.

---

## Serialization

```rust
pub mod hex_public_key {
    use super::*;

    pub fn serialize<S: Serializer>(
        value: &PublicKey,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(value.to_bytes()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<PublicKey, D::Error> {
        let bytes: <PublicKey as CryptoKey>::Bytes = decode_hex(deserializer)?
            .try_into()
            .map_err(|_| Error::custom("Invalid public key length"))?;

        Ok(PublicKey::from_bytes(&bytes))
    }
}
```

The `decode_hex` function reads a string and converts it to bytes with `hex::decode`. The `hex_hash` and `hex_signature` modules follow the same pattern, but their respective `from_bytes` return an `Option`.

---

## Decoding the signature

Reading a saved signature requires the inverse operation of `to_bytes`. The `CryptoSignature` trait is extended with a method that returns `None` if the bytes do not represent a signature:

```rust
pub trait CryptoSignature: Sized {
    type Bytes;

    fn to_bytes(&self) -> Self::Bytes;
    fn from_bytes(bytes: &Self::Bytes) -> Option<Self>;
}
```

The `Sized` bound is required in order to return `Self` inside an `Option`.

---

## The block

The block follows the same pattern and directly contains its own transactions:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Block {
    pub index: u32,
    #[serde(with = "hex_hash")]
    pub hash: Hash,
    #[serde(with = "hex_hash")]
    pub previous_block_hash: Hash,
    pub timestamp: u128,
    pub transactions: Vec<Transaction>,
    #[serde(with = "hex_public_key")]
    pub author: PublicKey,
    #[serde(with = "hex_signature")]
    pub signature: Signature,
    pub metadata: BlockMetadata,
}
```

---

## Exercise

- Implement the `hex_hash`, `hex_public_key`, and `hex_signature` modules;
- Implement `from_bytes` of `CryptoSignature` for the three backends, with `Signature::from_slice` for secp256k1 and `Signature::decode` for ML-DSA;
- Add `Serialize` and `Deserialize` to `Transaction`, `TransactionInput`, `TransactionOutput`, `Block`, and `BlockMetadata`;
- Write tests that convert a transaction and a block to JSON and back, verifying that the result matches the original.

---

## The block store

Blocks are added to the chain one at a time and are not modified. The store can therefore be a file to which one line per block is **appended**, without ever rewriting it:

```rust
pub struct BlockStore {
    file: File,
}

pub fn open(path: &Path) -> io::Result<Self> {
    let file = OpenOptions::new()
        .read(true)
        .create(true)
        .append(true)
        .open(path)?;

    Ok(Self { file })
}
```

---

## Writing to disk

The operating system may hold written data in a memory area of its own before transferring it to the disk. The `sync_data` method waits for the transfer to complete, so that the block survives even a sudden interruption:

```rust
pub fn append(&mut self, block: &Block) -> io::Result<()> {
    let mut line = serde_json::to_string(block)?;
    line.push('\n');

    self.file.write_all(line.as_bytes())?;
    self.file.sync_data()
}
```

---

## Reading the store

Reading moves the cursor back to the start of the file and decodes one line at a time:

```rust
pub fn read_blocks(&mut self) -> io::Result<Vec<Block>> {
    let mut content = String::new();

    self.file.seek(SeekFrom::Start(0))?;
    self.file.read_to_string(&mut content)?;

    let mut blocks = Vec::new();

    for line in content.lines() {
        blocks.push(serde_json::from_str(line)?);
    }

    Ok(blocks)
}
```

---

## Exercise

- Implement `BlockStore` in `blockchain/block_store.rs`, with the `open`, `append`, and `read_blocks` methods;
- Write a test that adds two blocks to the store, reopens the file, and verifies that the blocks read match the originals.

---

## Saving the blocks

All blocks go through the `add_block` method, regardless of their origin. It is therefore sufficient to save them at that point, after they have passed every check and before they are added to the chain:

```rust
if let Some(store) = &mut self.store {
    if let Err(cause) = store.append(&block) {
        error!("Unable to store block {}: {}", block.print_hash(), cause);
    }
}
```

The `store` field of `Blockchain` is an `Option<BlockStore>`, so the node can also operate without a store, as happens in the tests.

---

## Restore

On restart, the blocks read are reapplied with `add_block`:

```rust
pub fn restore_from(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut store = BlockStore::open(path)?;

    for block in store.read_blocks()? {
        let index = block.index;

        if !self.add_block(block) {
            return Err(format!("Stored block {} is not valid", index).into());
        }
    }

    self.store = Some(store);

    Ok(())
}
```

---

## Restore

When the blocks are reapplied, the unspent outputs rebuild themselves, and every block is subjected to the same checks as a new block.

The `store` field is set at the end of the loop, to prevent the blocks just read from being written a second time.

The genesis block is not saved, because it derives from the genesis file. The `run` command restores the store immediately after creating the chain:

```rust
blockchain
    .lock()
    .unwrap()
    .restore_from(&directory.join("chain.jsonl"))?;
```

---

## Exercise

- Add the `store` field to `Blockchain`, the saving in `add_block`, and the `restore_from` method;
- Modify the `run` command so that it restores the chain;
- Write a test that restarts a chain from its own store and verifies the height and the last block, activating the store with `restore_from` on a file that does not yet exist, and a test that verifies that restored blocks are not saved twice;
- Execute a transfer, restart the node, and check the balances.

---

## An altered store

The file resides on the disk of the node and can be modified. Reading it is therefore not sufficient: its contents must pass the same checks applied to any other block.

A block rejected during restore prevents the node from starting. Continuing while ignoring it would in fact produce an incomplete chain, on which the node would keep working without noticing.

---

## Exercise

Stop the node, delete an intermediate line from `chain.jsonl`, and restart it. Does the node start? What happens to the balances?

---

## A missing block

Without the deleted line, the subsequent blocks no longer connect to the chain. The `add_block` method keeps them among the pending ones and returns `true`: the restore treats them as accepted, and the node continues with an incomplete chain.

An accepted block is therefore not necessarily connected to the chain. The restore must check that the height is that of the block just read:

```rust
if !self.add_block(block) || self.current_index() != index {
    return Err(format!("Stored block {} is not valid", index).into());
}
```

---

## Exercise

- Modify `restore_from` so that it rejects a store with a missing block;
- Write a test that deletes an intermediate line from the file and verifies the rejection;
- Repeat the deletion and verify that the node refuses to start.

---

## The interrupted write

A node can be stopped at any moment, even during a write. In this case the last line of the file is incomplete, and decoding it fails.

The newline character is written last: a line without one was never completed and can be discarded without losing any confirmed block.

---

## The interrupted write

Reading finds the last newline character and removes from the file whatever follows it. An error in a complete line, instead, prevents startup:

```rust
let complete = content.rfind('\n').map_or(0, |position| position + 1);

if complete < content.len() {
    self.file.set_len(complete as u64)?;
}

let mut blocks = Vec::new();

for line in content[..complete].lines() {
    blocks.push(serde_json::from_str(line)?);
}
```

---

## Exercise

- Modify `read_blocks` so that it discards an incomplete line, and write the corresponding test;
- Stop the node with Ctrl-C, remove the last characters from `chain.jsonl` with `truncate -s -12`, and restart it;
- Stop the node, modify the `timestamp` of a block in the file, and verify that the node refuses to start.

---

## Open questions

The node now keeps its chain between one start and the next. Still to be addressed:

- Communication between nodes, required to share transactions and blocks;
- Verification that turns are respected in the blocks produced.
