use super::hash::{Hashable, H256};

fn hash_pair(left: &H256, right: &H256) -> H256 {
    let mut combined = [0u8; 64];
    combined[..32].copy_from_slice(left.as_ref());
    combined[32..].copy_from_slice(right.as_ref());
    ring::digest::digest(&ring::digest::SHA256, &combined).into()
}

/// A Merkle tree.
#[derive(Debug, Default)]
pub struct MerkleTree {
    levels: Vec<Vec<H256>>,
    leaf_size: usize,
}

impl MerkleTree {
    pub fn new<T>(data: &[T]) -> Self
    where
        T: Hashable,
    {
        if data.is_empty() {
            return Self {
                levels: Vec::new(),
                leaf_size: 0,
            };
        }

        let leaf_size = data.len();
        let mut current_level: Vec<H256> = data.iter().map(|item| item.hash()).collect();
        let mut levels = Vec::new();

        while current_level.len() > 1 {
            if current_level.len() % 2 == 1 {
                let last = *current_level.last().unwrap();
                current_level.push(last);
            }

            levels.push(current_level.clone());

            let mut next_level = Vec::with_capacity(current_level.len() / 2);
            for pair in current_level.chunks_exact(2) {
                next_level.push(hash_pair(&pair[0], &pair[1]));
            }
            current_level = next_level;
        }

        levels.push(current_level);

        Self { levels, leaf_size }
    }

    pub fn root(&self) -> H256 {
        match self.levels.last() {
            Some(top) if !top.is_empty() => top[0],
            _ => H256::default(),
        }
    }

    /// Returns the Merkle Proof of data at index i
    pub fn proof(&self, index: usize) -> Vec<H256> {
        if self.leaf_size == 0 || index >= self.leaf_size {
            return Vec::new();
        }

        let mut proof = Vec::new();
        let mut idx = index;

        for level in self.levels.iter().take(self.levels.len().saturating_sub(1)) {
            let sibling_idx = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            if sibling_idx < level.len() {
                proof.push(level[sibling_idx]);
            }
            idx /= 2;
        }

        proof
    }
}

/// Verify that the datum hash with a vector of proofs will produce the Merkle root. Also need the
/// index of datum and `leaf_size`, the total number of leaves.
pub fn verify(root: &H256, datum: &H256, proof: &[H256], index: usize, leaf_size: usize) -> bool {
    if leaf_size == 0 || index >= leaf_size {
        return false;
    }

    let mut current = *datum;
    let mut idx = index;
    let mut level_count = leaf_size;

    for sibling in proof {
        if level_count % 2 == 1 && idx == level_count - 1 {
            current = hash_pair(&current, &current);
        } else if idx % 2 == 0 {
            current = hash_pair(&current, sibling);
        } else {
            current = hash_pair(sibling, &current);
        }

        idx /= 2;
        level_count = level_count.div_ceil(2);
    }

    &current == root
}
// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. BEFORE TEST

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::hash::H256;

    macro_rules! gen_merkle_tree_data {
        () => {{
            vec![
                (hex!("0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d")).into(),
                (hex!("0101010101010101010101010101010101010101010101010101010101010202")).into(),
            ]
        }};
    }

    #[test]
    fn merkle_root() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let root = merkle_tree.root();
        assert_eq!(
            root,
            (hex!("6b787718210e0b3b608814e04e61fde06d0df794319a12162f287412df3ec920")).into()
        );
        // "b69566be6e1720872f73651d1851a0eae0060a132cf0f64a0ffaea248de6cba0" is the hash of
        // "0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d"
        // "965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f" is the hash of
        // "0101010101010101010101010101010101010101010101010101010101010202"
        // "6b787718210e0b3b608814e04e61fde06d0df794319a12162f287412df3ec920" is the hash of
        // the concatenation of these two hashes "b69..." and "965..."
        // notice that the order of these two matters
    }

    #[test]
    fn merkle_proof() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let proof = merkle_tree.proof(0);
        assert_eq!(proof,
                   vec![hex!("965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f").into()]
        );
        // "965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f" is the hash of
        // "0101010101010101010101010101010101010101010101010101010101010202"
    }

    #[test]
    fn merkle_verifying() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let proof = merkle_tree.proof(0);
        assert!(verify(&merkle_tree.root(), &input_data[0].hash(), &proof, 0, input_data.len()));
    }
}

// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. AFTER TEST