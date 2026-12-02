use crate::types::block::Block;
use crate::types::hash::{Hashable, H256};
use std::collections::HashMap;

pub struct Blockchain {
    blocks: HashMap<H256, Block>,
    heights: HashMap<H256, usize>,
    tip: H256,
    max_height: usize,
}

impl Blockchain {
    /// Create a new blockchain, only containing the genesis block
    pub fn new() -> Self {
        let genesis = Block::default();
        let genesis_hash = genesis.hash();

        let mut blocks = HashMap::new();
        blocks.insert(genesis_hash, genesis);

        let mut heights = HashMap::new();
        heights.insert(genesis_hash, 0);

        Self {
            blocks,
            heights,
            tip: genesis_hash,
            max_height: 0,
        }
    }

    /// Insert a block into blockchain
    pub fn insert(&mut self, block: &Block) {
        let parent_hash = block.get_parent();
        let parent_height = match self.heights.get(&parent_hash) {
            Some(&h) => h,
            None => return,
        };

        let block_hash = block.hash();
        let block_height = parent_height + 1;

        self.blocks.insert(block_hash, block.clone());
        self.heights.insert(block_hash, block_height);

        if block_height > self.max_height {
            self.max_height = block_height;
            self.tip = block_hash;
        }
    }

    /// Get the last block's hash of the longest chain
    pub fn tip(&self) -> H256 {
        self.tip
    }

    /// Get all blocks' hashes of the longest chain, ordered from genesis to the tip
    pub fn all_blocks_in_longest_chain(&self) -> Vec<H256> {
        let mut chain = Vec::new();
        let mut curr_hash = self.tip;

        while let Some(block) = self.blocks.get(&curr_hash) {
            chain.push(curr_hash);
            let parent_hash = block.get_parent();
            if curr_hash == parent_hash || !self.blocks.contains_key(&parent_hash) {
                break;
            }
            curr_hash = parent_hash;
        }

        chain.reverse();
        chain
    }

    pub fn contains_block(&self, hash: &H256) -> bool {
        self.blocks.contains_key(hash)
    }

    pub fn get_block(&self, hash: &H256) -> Option<Block> {
        self.blocks.get(hash).cloned()
    }
}

// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. BEFORE TEST

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::block::generate_random_block;
    use crate::types::hash::Hashable;

    #[test]
    fn insert_one() {
        let mut blockchain = Blockchain::new();
        let genesis_hash = blockchain.tip();
        let block = generate_random_block(&genesis_hash);
        blockchain.insert(&block);
        assert_eq!(blockchain.tip(), block.hash());
    }
}

// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. AFTER TEST