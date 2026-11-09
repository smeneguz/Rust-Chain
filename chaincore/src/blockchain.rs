use std::{
    collections::{HashMap, HashSet},
    error::Error,
    path::Path,
};

use block_store::BlockStore;
use log::{debug, error, info, warn};
use totals::Totals;
use utxo_set::UtxoSet;

use crate::{
    block::{block_header::BlockHeader, Block},
    crypto::{Hash, KeyPair, PublicKey},
    errors::{BlockValidationError, TxValidationError},
    mempool::{mempool_entry::MempoolEntry, Mempool},
    transaction::{transaction_output::TransactionOutput, Transaction},
};

pub mod block_store;
pub mod totals;
pub mod utxo;
pub mod utxo_ref;
pub mod utxo_set;

const MAX_PENDING_BLOCKS_PER_HASH: usize = 32;
const MAX_SIDE_BLOCKS: usize = 1024;

pub type BlockVerifier = Box<dyn Fn(&Blockchain, &Block) -> bool + Send>;

fn total_work(blocks: &[Block]) -> u128 {
    blocks.iter().fold(0, |total: u128, block| {
        total.saturating_add(block.metadata.work())
    })
}

pub struct Blockchain {
    id: String,
    store: Option<BlockStore>,
    mempool: Mempool,
    utxo_set: UtxoSet,
    blocks: Vec<Block>,
    block_by_hash: HashMap<Hash, usize>,
    pending_blocks: HashMap<Hash, HashSet<Block>>,
    side_blocks: HashMap<Hash, Block>,
    block_verifier: Option<BlockVerifier>,
    block_reward: u64,
}

impl Blockchain {
    pub fn set_block_reward(&mut self, block_reward: u64) {
        self.block_reward = block_reward;
    }

    pub fn set_block_verifier(&mut self, verifier: BlockVerifier) {
        self.block_verifier = Some(verifier);
    }

    pub fn get_id(&self) -> &str {
        return &self.id;
    }

    pub fn validate_block(&self, block: &Block) -> bool {
        // Check for block validity in isolation
        if !block.is_valid() {
            return false;
        }

        if !block.is_genesis_block() && !self.is_accepted_by_verifier(block) {
            return false;
        }

        // Check for block validity in the blockchain
        if !self.is_block_double_spend_free(block) {
            return false;
        }

        if !self.check_block_transaction_totals(block) {
            return false;
        }

        if !self.check_block_coinbase(block) {
            return false;
        }

        block
            .transactions
            .iter()
            .all(|tx| self.has_authorized_inputs(tx))
    }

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

        match (
            coinbase.get_output_total(),
            self.calculate_block_fees(block),
        ) {
            (Some(total), Ok(fees)) => fees
                .checked_add(self.block_reward)
                .is_some_and(|limit| total <= limit),
            _ => false,
        }
    }

    pub fn has_authorized_inputs(&self, tx: &Transaction) -> bool {
        tx.inputs
            .iter()
            .all(|input| match self.utxo_set.get_utxo_for_input(input) {
                Ok(utxo) => {
                    utxo.output.recipient == input.public_key
                        && input.verify(&input.public_key, &tx.outputs)
                }
                Err(_) => false,
            })
    }

    fn is_accepted_by_verifier(&self, block: &Block) -> bool {
        match &self.block_verifier {
            Some(verifier) => verifier(self, block),
            None => true,
        }
    }

    pub fn get_outputs_for_transaction_inputs(
        &self,
        tx: &Transaction,
    ) -> Result<Vec<&TransactionOutput>, TxValidationError> {
        let mut outputs = Vec::<&TransactionOutput>::new();

        for input in &tx.inputs {
            let utxo = self.utxo_set.get_utxo_for_input(input)?;
            outputs.push(&utxo.output);
        }

        Ok(outputs)
    }

    pub fn is_block_double_spend_free(&self, block: &Block) -> bool {
        for tx in &block.transactions {
            if tx.is_coinbase_tx() {
                continue;
            }

            for input in &tx.inputs {
                let utxo = match self.utxo_set.get_utxo_for_input(input) {
                    Ok(utxo) => utxo,
                    Err(_) => return false,
                };

                if let Some(index) = utxo.spent_in_block {
                    if index != block.index {
                        return false;
                    }
                }
            }
        }

        true
    }

    pub fn get_balance(&self, owner: &PublicKey) -> u64 {
        self.utxo_set
            .unspent_for(owner)
            .iter()
            .map(|(_, utxo)| utxo.output.amount)
            .sum()
    }

    pub fn create_transfer(
        &self,
        sender: &KeyPair,
        recipient: &PublicKey,
        amount: u64,
        fee: u64,
    ) -> Option<Transaction> {
        let required = amount.checked_add(fee)?;
        let mut spent = Vec::new();
        let mut total = 0;

        for (utxo_ref, utxo) in self.utxo_set.unspent_for(&sender.public_key) {
            if total >= required {
                break;
            }

            spent.push((utxo_ref.transaction_hash, utxo_ref.output_index));
            total += utxo.output.amount;
        }

        if required == 0 || total < required {
            return None;
        }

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

        Some(Transaction::transfer(&spent, sender, outputs))
    }

    pub fn get_transaction_totals(&self, tx: &Transaction) -> Result<Totals, TxValidationError> {
        let tx_input_outputs = self.get_outputs_for_transaction_inputs(tx)?;

        Totals::for_transaction(tx, tx_input_outputs).ok_or(TxValidationError::AmountOverflow)
    }

    pub fn get_block_transaction_totals(&self, block: &Block) -> Result<Totals, TxValidationError> {
        let mut totals = Totals::new();

        for tx in &block.transactions {
            if tx.is_coinbase_tx() {
                continue;
            }

            let tx_totals = self.get_transaction_totals(tx)?;
            totals += tx_totals;
        }

        Ok(totals)
    }

    pub fn calculate_transaction_fees(&self, tx: &Transaction) -> Result<u64, TxValidationError> {
        if tx.is_coinbase_tx() {
            return Ok(0);
        }

        let totals = self.get_transaction_totals(tx)?;

        return Ok(totals.input - totals.output);
    }

    pub fn calculate_block_fees(&self, block: &Block) -> Result<u64, TxValidationError> {
        let totals = self.get_block_transaction_totals(block)?;

        Ok(totals.input - totals.output)
    }

    pub fn check_block_transaction_totals(&self, block: &Block) -> bool {
        for tx in &block.transactions {
            if tx.is_coinbase_tx() {
                continue;
            }

            let totals = match self.get_transaction_totals(tx) {
                Ok(totals) => totals,
                Err(_) => return false,
            };

            if !totals.is_valid() {
                return false;
            }
        }

        true
    }

    pub fn get_previous_block<'a>(
        &'a self,
        block: &'a Block,
    ) -> Result<&'a Block, BlockValidationError<'a>> {
        self.block_by_hash
            .get(&block.previous_block_hash)
            .map(|&i| &self.blocks[i])
            .ok_or(BlockValidationError::InvalidBlock(block))
    }

    pub fn is_valid_genesis_block(&self, block: &Block) -> bool {
        if !block.is_genesis_block() {
            return false;
        }

        self.blocks.is_empty() || self.blocks.first().unwrap().hash == block.hash
    }

    pub fn has_valid_parent_block(&self, block: &Block) -> bool {
        if block.is_genesis_block() {
            return self.is_valid_genesis_block(block);
        }

        self.get_previous_block(block).is_ok()
    }

    pub fn check_block_index(&self, block: &Block) -> bool {
        if block.is_genesis_block() {
            return self.is_valid_genesis_block(block);
        }

        match self.get_previous_block(block) {
            Ok(previous_block) => previous_block.index == block.index - 1,
            Err(_) => false,
        }
    }

    pub fn get_block_with_index(&self, index: u32) -> Result<&Block, BlockValidationError> {
        self.blocks
            .iter()
            .find(|b| b.index == index)
            .ok_or(BlockValidationError::InvalidBlockIndex(index))
    }

    pub fn get_blocks_from(&self, index: u32, limit: usize) -> Vec<Block> {
        self.blocks
            .iter()
            .filter(|block| block.index >= index)
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn get_headers(&self) -> Vec<BlockHeader> {
        self.blocks.iter().map(Block::header).collect()
    }

    pub fn has_block(&self, hash: &Hash) -> bool {
        self.block_by_hash.contains_key(hash) || self.side_blocks.contains_key(hash)
    }

    pub fn side_blocks_count(&self) -> usize {
        self.side_blocks.len()
    }

    fn is_competing_block(&self, block: &Block) -> bool {
        block.metadata.work() > 0
            && self.is_initialized()
            && block.previous_block_hash != self.get_current_block().hash
            && self.has_block(&block.previous_block_hash)
    }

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

    fn can_attach(&self, block: &Block) -> bool {
        self.validate_block(block)
            && self.has_valid_parent_block(block)
            && self.check_block_index(block)
    }

    fn attach_block(&mut self, block: Block) {
        self.mempool.remove_transactions_for_block(&block);
        self.utxo_set.update_utxos_for_block(&block);
        self.cleanup_mempool();

        self.block_by_hash.insert(block.hash, self.blocks.len());
        self.blocks.push(block);
    }

    fn detach_tip(&mut self) -> Option<Block> {
        let block = self.blocks.pop()?;

        self.block_by_hash.remove(&block.hash);
        self.utxo_set.revert_block(&block);

        Some(block)
    }

    fn try_reorganize(&mut self, tip: Hash) {
        let mut branch = Vec::new();
        let mut cursor = tip;

        while let Some(block) = self.side_blocks.get(&cursor) {
            cursor = block.previous_block_hash;
            branch.push(block.clone());
        }

        let Some(&ancestor) = self.block_by_hash.get(&cursor) else {
            return;
        };

        branch.reverse();

        if total_work(&branch) > total_work(&self.blocks[ancestor + 1..]) {
            self.reorganize(ancestor, branch);
        }
    }

    fn reorganize(&mut self, ancestor: usize, branch: Vec<Block>) {
        let mut removed = Vec::new();

        while self.blocks.len() > ancestor + 1 {
            removed.extend(self.detach_tip());
        }

        for (position, block) in branch.iter().enumerate() {
            if !self.can_attach(block) {
                warn!("Branch refused at block {}", block.print_hash());
                self.side_blocks.remove(&block.hash);

                for _ in 0..position {
                    self.detach_tip();
                }

                for block in removed.into_iter().rev() {
                    self.attach_block(block);
                }

                return;
            }

            self.side_blocks.remove(&block.hash);
            self.attach_block(block.clone());
        }

        if let Some(store) = &mut self.store {
            if let Err(cause) = store.rewrite(&self.blocks[1..]) {
                error!("Unable to store the reorganized chain: {}", cause);
            }
        }

        info!(
            "Chain reorganized: {} blocks replaced by {}",
            removed.len(),
            branch.len()
        );

        for block in removed {
            for tx in block.transactions.iter().filter(|tx| !tx.is_coinbase_tx()) {
                self.add_transaction(tx.clone());
            }

            self.side_blocks.insert(block.hash, block);
        }

        self.try_attach_pending_blocks();
    }

    pub fn add_block(&mut self, block: Block) -> bool {
        debug!("Adding block with hash {}", block.print_hash());

        if !block.is_valid() {
            warn!("Block with hash {} is not valid!", block.print_hash());

            return false;
        }

        if self.has_block(&block.hash) {
            debug!("Block {} is already known", block.print_hash());

            return false;
        }

        if self.is_competing_block(&block) {
            return self.add_side_block(block);
        }

        if self.get_block_with_index(block.index).is_ok() {
            debug!(
                "Block with index {} already exists, discarding block {}",
                block.index,
                block.print_hash()
            );

            return false;
        }

        if !self.is_initialized() && block.index > 0 {
            debug!(
                "Can'add block {} right now, adding to pending blocks...",
                block.print_hash()
            );
            self.add_to_pending_blocks(block);

            return true;
        }

        if self.is_initialized() && block.index != self.current_index() + 1 {
            debug!(
                "Can'add block {} right now, adding to pending blocks...",
                block.print_hash()
            );
            self.add_to_pending_blocks(block);

            return true;
        }

        if !self.can_attach(&block) {
            warn!("Block {} cannot be attached", block.print_hash());

            return false;
        }

        if let Some(store) = &mut self.store {
            if let Err(cause) = store.append(&block) {
                error!("Unable to store block {}: {}", block.print_hash(), cause);
            }
        }

        self.attach_block(block);

        info!(
            "Block {} added correctly at index {}",
            self.get_current_block().print_hash(),
            self.current_index()
        );

        self.try_attach_pending_blocks();

        true
    }

    pub fn add_to_pending_blocks(&mut self, block: Block) -> bool {
        if self.block_by_hash.get(&block.previous_block_hash).is_some() {
            // if the block referenced by the candidate's previous block hash
            // is already on-chain then this is not a valid candidate, we
            // just discard it
            warn!(
                "Candidate block {} discarded because previous block hash {} is already on chain",
                block.print_hash(),
                block.print_previous_block_hash()
            );
            return false;
        }

        let v = self
            .pending_blocks
            .entry(block.previous_block_hash)
            .or_insert(HashSet::new());

        if v.len() >= MAX_PENDING_BLOCKS_PER_HASH {
            warn!(
                "Candidate block {} discarded because limit reached",
                block.print_hash(),
            );

            return false;
        }

        let block_hash_string = block.print_hash();
        if v.insert(block) {
            debug!(
                "Candidate block {} added to pending blocks",
                block_hash_string
            );
        } else {
            debug!(
                "Candidate block {} already in pending blocks, ignoring...",
                block_hash_string
            );
        }

        true
    }

    pub fn try_attach_pending_blocks(&mut self) {
        let current_block_hash = self.get_current_block().hash;

        let next_block: Option<Block> = self
            .pending_blocks
            .get(&current_block_hash)
            .unwrap_or(&HashSet::new())
            .iter()
            .filter(|b| b.index == self.current_index() + 1)
            .min_by_key(|b| b.timestamp)
            .cloned();

        if let Some(block) = next_block {
            debug!(
                "Found valid candidate {}, adding to chain",
                block.print_hash()
            );

            let discarded_block_count = self
                .pending_blocks
                .get(&current_block_hash)
                .unwrap_or(&HashSet::new())
                .iter()
                .filter(|b| b.hash != block.hash)
                .count();

            if discarded_block_count > 0 {
                debug!(
                    "Discarding {} candidate blocks for the same previous block hash {}",
                    discarded_block_count,
                    block.print_previous_block_hash()
                );
            }

            self.add_block(block);
            self.pending_blocks.remove(&current_block_hash);
        }
    }

    pub fn restore_from(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let mut store = BlockStore::open(path)?;

        for block in store.read_blocks()? {
            let index = block.index;

            if !self.add_block(block) || self.current_index() != index {
                return Err(format!("Stored block {} is not valid", index).into());
            }
        }

        self.store = Some(store);

        Ok(())
    }

    pub fn pending_blocks_count(&self) -> usize {
        self.pending_blocks.values().map(|v| v.len()).sum()
    }

    pub fn is_initialized(&self) -> bool {
        self.blocks.len() > 0
    }

    pub fn get_current_block(&self) -> &Block {
        self.blocks
            .iter()
            .find(|x| x.index == self.current_index())
            .unwrap()
    }

    pub fn current_index(&self) -> u32 {
        self.blocks.iter().map(|b| b.index).max().unwrap_or(0)
    }

    pub fn get_mempool(&self) -> &Mempool {
        &self.mempool
    }

    pub fn get_mempool_length(&self) -> usize {
        self.mempool.current_size()
    }

    pub fn cleanup_mempool(&mut self) {
        for entry in &self.mempool.get_pending_entries() {
            if !self.check_transaction(&entry.tx) {
                self.mempool.remove_entry(entry);
            }
        }
    }

    pub fn check_transaction(&self, tx: &Transaction) -> bool {
        let tx_hash = tx.print_hash();

        for input in &tx.inputs {
            if !self.utxo_set.is_input_valid(input) {
                warn!(
                    "Transaction {} discarded because an input has missing UTXO: {:?}",
                    tx_hash, input
                );
                return false;
            }

            if self.utxo_set.is_input_spent(input) {
                warn!(
                    "Transaction {} discarded because it contains an already spent input: {:?}",
                    tx_hash, input
                );
                return false;
            }
        }

        if !self.has_authorized_inputs(tx) {
            warn!(
                "Transaction {} discarded because an input is not authorized",
                tx_hash
            );
            return false;
        }

        true
    }

    pub fn add_transaction(&mut self, tx: Transaction) -> bool {
        let totals = match self.get_transaction_totals(&tx) {
            Ok(totals) => totals,
            Err(error) => {
                debug!("Invalid transaction received: {:?}", error);
                return false;
            }
        };

        let tx_hash = tx.print_hash();
        debug!("Received transaction {}", tx_hash);

        if !totals.is_valid() {
            warn!(
                "Transaction {} discarded because it spends more than its inputs",
                tx_hash
            );
            return false;
        }

        if !self.check_transaction(&tx) {
            return false;
        }

        if tx
            .inputs
            .iter()
            .any(|input| self.mempool.is_output_reserved(input))
        {
            debug!(
                "Transaction {} discarded because an input is reserved by a pending transaction",
                tx_hash
            );
            return false;
        }

        if !self
            .mempool
            .add_entry(MempoolEntry::new(tx, totals.calculate_fee()))
        {
            return false;
        }

        debug!("Transaction {} added to mempool", tx_hash);

        true
    }

    pub fn new(id: &str) -> Self {
        info!("Creating new blockchain...");

        Blockchain {
            id: String::from(id),
            store: None,
            mempool: Mempool::new(),
            utxo_set: UtxoSet::new(),
            blocks: vec![],
            block_by_hash: HashMap::new(),
            pending_blocks: HashMap::new(),
            side_blocks: HashMap::new(),
            block_verifier: None,
            block_reward: 0,
        }
    }

    pub fn from_genesis(id: &str, genesis: Block) -> Self {
        let mut blockchain = Self::new(id);

        blockchain.add_block(genesis);

        blockchain
    }
}

#[cfg(test)]
mod fork_tests;
#[cfg(test)]
mod tests;
