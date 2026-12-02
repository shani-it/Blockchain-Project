use crate::types::hash::{Hashable, H256};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Header {
    pub parent: H256,
    pub nonce: u32,
    pub difficulty: H256,
    pub timestamp: u128,
    pub merkle_root: H256,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Content {
    pub data: Vec<crate::types::transaction::SignedTransaction>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Block {
    pub header: Header,
    pub content: Content,
}

impl Hashable for Header {
    fn hash(&self) -> H256 {
        let serialized = bincode::serialize(self).expect("failed to serialize block header");
        ring::digest::digest(&ring::digest::SHA256, &serialized).into()
    }
}

impl Hashable for Block {
    fn hash(&self) -> H256 {
        self.header.hash()
    }
}

impl Block {
    pub fn get_parent(&self) -> H256 {
        self.header.parent
    }

    pub fn get_difficulty(&self) -> H256 {
        self.header.difficulty
    }
}

#[cfg(any(test, test_utilities))]
pub fn generate_random_block(parent: &H256) -> Block {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let nonce: u32 = rng.gen();
    let difficulty_bytes: [u8; 32] = [0xff; 32];
    let difficulty = H256::from(difficulty_bytes);
    let timestamp: u128 = rng.gen();
    let merkle_root_bytes: [u8; 32] = rng.gen();
    let merkle_root = H256::from(merkle_root_bytes);

    let header = Header {
        parent: *parent,
        nonce,
        difficulty,
        timestamp,
        merkle_root,
    };

    let content = Content { data: Vec::new() };

    Block { header, content }
}