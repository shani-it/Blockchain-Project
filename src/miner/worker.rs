use crate::blockchain::Blockchain;
use crate::network::message::Message;
use crate::network::server::Handle as ServerHandle;
use crate::types::block::Block;
use crate::types::hash::Hashable;
use crossbeam::channel::Receiver;
use log::info;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
pub struct Worker {
    server: ServerHandle,
    finished_block_chan: Receiver<Block>,
    blockchain: Arc<Mutex<Blockchain>>,
}

impl Worker {
    pub fn new(
        server: &ServerHandle,
        finished_block_chan: Receiver<Block>,
        blockchain: &Arc<Mutex<Blockchain>>,
    ) -> Self {
        Self {
            server: server.clone(),
            finished_block_chan,
            blockchain: Arc::clone(blockchain),
        }
    }

    pub fn start(self) {
        thread::Builder::new()
            .name("miner-worker".to_string())
            .spawn(move || {
                self.worker_loop();
            })
            .unwrap();
        info!("Miner initialized into paused mode");
    }

    fn worker_loop(&self) {
        loop {
            let block = self
                .finished_block_chan
                .recv()
                .expect("Receive finished block error");
            let block_hash = block.hash();
            {
                let mut chain = self.blockchain.lock().unwrap();
                chain.insert(&block);
            }
            self.server
                .broadcast(Message::NewBlockHashes(vec![block_hash]));
        }
    }
}