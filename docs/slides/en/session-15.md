---
marp: true
theme: default
---

<style>
    pre {
        tab-size: 2;
    }
</style>

## Session 15

The network: blocks and synchronization

---

## Blocks on the network

The nodes are connected to each other and exchange transactions. To agree on a single chain, they must now share the blocks they produce, and a node that connects late must be able to retrieve the earlier ones.

---

## Announcing blocks

Blocks propagate on a second topic. Gossipsub already takes care of forwarding messages, so each node must publish only the blocks of which it is the author.

The node remembers the height of the last block examined, initially that of the chain, and compares the author of the subsequent blocks with its own identity:

```rust
for block in blocks {
    if block.author == self.identity {
        let data = serde_json::to_vec(&block).expect("Unable to encode a block");

        if !self.publish(self.blocks_topic.clone(), data) {
            return;
        }
    }

    self.last_announced_block = block.index;
}
```

---

## Announcing blocks

The blocks to examine are obtained with a new method of `Blockchain`, which limits their number:

```rust
pub fn get_blocks_from(&self, index: u32, limit: usize) -> Vec<Block> {
    self.blocks
        .iter()
        .filter(|block| block.index >= index)
        .take(limit)
        .cloned()
        .collect()
}
```

A block received from the network is decoded and passed to the `add_block` method, as happens for transactions.

---

## Exercise

- Add the `rustchain-blocks` topic and implement `get_blocks_from`, `announce_blocks`, to be invoked together with `announce_transactions`, and `receive_block`, with a `MAX_BLOCKS_PER_BATCH` of 256;
- Add to `start_network` the parameter with the public key of the node;
- Create a genesis file with two validators and copy it to both nodes;
- Start the nodes, execute a transfer, and verify that the balances match on the two nodes.

---

## Synchronization

Gossipsub delivers messages to the nodes connected at the moment of publication. A node that connects late does not receive the earlier blocks and therefore cannot connect the new ones to its chain.

Retrieving the past requires a different interaction, in which a node asks a specific peer for the missing blocks: the **request-response** protocol of libp2p opens a stream, sends a request, and waits for the response.

---

## Synchronization

The request indicates the height to start from, and the response contains the corresponding blocks:

```rust
pub struct SyncRequest {
    pub from_index: u32,
}

pub struct SyncResponse {
    pub blocks: Vec<Block>,
}

pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
    pub sync: request_response::json::Behaviour<SyncRequest, SyncResponse>,
}
```

The two structs derive `Serialize`, `Deserialize`, `Debug`, and `Clone`. The protocol is registered with the name `/rustchain/sync/1`, and its messages use the same JSON format.

---

## The request

The node requests the blocks following the last one in its possession:

```rust
fn request_sync(&mut self, peer: PeerId) {
    let from_index = self.blockchain.lock().unwrap().current_index() + 1;

    self.swarm
        .behaviour_mut()
        .sync
        .send_request(&peer, SyncRequest { from_index });
}
```

The request is sent on two occasions: upon connection with a peer, and when a received block has a height greater than the expected one, in which case it is addressed to the peer indicated by `propagation_source`.

---

## The response

The peer responds through the channel associated with the request. The number of blocks per response is limited, to contain the size of the message:

```rust
fn answer_sync(
    &mut self,
    request: SyncRequest,
    channel: ResponseChannel<SyncResponse>,
) {
    let blocks = self
        .blockchain
        .lock()
        .unwrap()
        .get_blocks_from(request.from_index, MAX_BLOCKS_PER_BATCH);

    // ...
}
```

---

## The response

The blocks are sent through the channel. Sending can fail, for example if the peer has disconnected in the meantime:

```rust
if self
    .swarm
    .behaviour_mut()
    .sync
    .send_response(channel, SyncResponse { blocks })
    .is_err()
{
    warn!("Unable to answer a synchronization request");
}
```

---

## Applying the blocks

The blocks are added while keeping exclusive access to the chain, to prevent consensus from producing a block on a partial state.

A response containing the maximum number of blocks indicates that there may be others, so the node makes a new request.

---

## Applying the blocks

```rust
fn receive_sync(&mut self, peer: PeerId, response: SyncResponse) {
    let has_more = response.blocks.len() == MAX_BLOCKS_PER_BATCH;

    {
        let mut blockchain = self.blockchain.lock().unwrap();

        for block in response.blocks {
            blockchain.add_block(block);
        }
    }

    if has_more {
        self.request_sync(peer);
    }
}
```

---

## Exercise

- Add the protocol to the behaviour with `request_response::json::Behaviour::new`, handle the `NodeBehaviourEvent::Sync` event in `handle_event`, and implement `request_sync`, `answer_sync`, and `receive_sync`;
- Write a test in which a node with only the genesis block connects to a peer with a longer chain;
- Start two validators, execute a transfer, start a third node, and verify that it reaches the same height and the same balances.

---

## Exercise

Start two validators, adding the address of each to the configuration of the other, and let them produce a few blocks.

Stop one of the two, delete its `chain.jsonl` file, and restart it. Repeat the test from the beginning, starting with the other validator: the outcome depends on which of the two produces the first block. Run the nodes with `RUST_LOG=info` and compare the height and the hash of the blocks: what happens?

---

## A validator without a store

In Proof of Authority, each height corresponds to a single validator: two nodes that follow the rules should never produce different blocks at the same height.

A node that has lost its store, or that is connecting for the first time, however, starts again from the genesis block, and consensus starts before synchronization has finished. The genesis timestamp is far in the past, so the block time has already elapsed: if it is its turn, the validator immediately produces a new block.

---

## A validator without a store

The block produced in this way occupies a height that has already been assigned. The blocks received through synchronization are discarded, because they do not connect to the new block, and the node remains isolated from the rest of the network.

Since turns follow one another, the other validators also stop, waiting for a block they do not receive: the chain stops advancing.

A validator must not produce blocks until it knows the state of the chain.

---

## Waiting for synchronization

A channel from the standard library allows the network thread to report the completion of the first synchronization. The `start_network` function returns its receiving end:

```rust
pub fn start_network(
    settings: NetworkSettings,
    blockchain: Arc<Mutex<Blockchain>>,
    identity: PublicKey,
) -> Receiver<()> {
    let (synchronized, receiver) = mpsc::channel();

    // ...

    receiver
}
```

---

## Waiting for synchronization

The network sends the signal after applying an incomplete response, which indicates that there are no further blocks:

```rust
if has_more {
    self.request_sync(peer);
} else {
    let _ = self.synchronized.send(());
}
```

The signal may be sent more than once, and any send error has no consequences: the wait concerns only the startup of the node.

---

## Waiting for synchronization

The `run` command waits for the signal before starting consensus:

```rust
if !config.nodes.is_empty() {
    let _ = synchronized.recv_timeout(INITIAL_SYNC_TIMEOUT);
}
```

The time limit prevents multiple validators started at the same time from waiting for each other. A node does not retry the connection: it is advisable to start the nodes at least one second apart.

A node contacts the listed peers only at startup: each validator must therefore list the others in its own configuration, in order to find them again after a restart.

---

## Exercise

- Modify `start_network` and `receive_sync` so that they signal the completion of the first synchronization;
- Start the network before consensus in the `run` command and wait for the signal with an `INITIAL_SYNC_TIMEOUT` of 5 seconds;
- Write a test that verifies that the signal arrives after the blocks have been applied;
- Repeat the deletion of the store and the restart of the validators, and verify that the chain resumes with the same blocks on both nodes.

---

## Exercise

The network is made up of independently written clients:

- Agree on a common genesis file and set `host` to `0.0.0.0`;
- Connect one's own client to that of another participant;
- Execute transfers and verify that all nodes agree on height and balances;
- In case of disagreement, identify the field or rule that caused it.

---

## Open questions

The nodes are now able to exchange transactions and blocks and to reach the same state. Still to be addressed:

- Verification that turns are respected in the blocks received;
- The behavior of the network when a participant stops following the rules.
