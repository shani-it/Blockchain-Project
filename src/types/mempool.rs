use crate::types::transaction::SignedTransaction;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Mempool {
    queue: VecDeque<SignedTransaction>,
}

impl Mempool {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, tx: SignedTransaction) {
        self.queue.push_back(tx);
    }

    pub fn pop(&mut self) -> Option<SignedTransaction> {
        self.queue.pop_front()
    }

    pub fn pop_n(&mut self, n: usize) -> Vec<SignedTransaction> {
        let mut txs = Vec::new();
        for _ in 0..n {
            match self.queue.pop_front() {
                Some(tx) => txs.push(tx),
                None => break,
            }
        }
        txs
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}