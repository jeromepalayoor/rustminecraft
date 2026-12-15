use std::collections::HashSet;
use std::sync::mpsc;
use std::thread;

use crate::world::chunk::Chunk;

pub struct ChunkLoader {
    request_tx: mpsc::Sender<(i32, i32)>,
    result_rx: mpsc::Receiver<Chunk>,
    pending: HashSet<(i32, i32)>,
}

impl ChunkLoader {
    pub fn new() -> ChunkLoader {
        let (request_tx, request_rx) = mpsc::channel::<(i32, i32)>();
        let (result_tx, result_rx) = mpsc::channel::<Chunk>();

        thread::spawn(move || {
            for (cx, cz) in request_rx {
                let c: Chunk = Chunk::new(cx, cz);
                if result_tx.send(c).is_err() {
                    break;
                }
            }
        });

        let pending = HashSet::new();

        ChunkLoader { request_tx, result_rx, pending }
    }

    pub fn request(&mut self, cx: i32, cz: i32) {
        if !self.pending.contains(&(cx, cz)) {
            self.pending.insert((cx, cz));
            let _ = self.request_tx.send((cx, cz));
        }
    }

    pub fn poll(&mut self) -> Option<Chunk> {
        match self.result_rx.try_recv() {
            Ok(c) => {
                self.pending.remove(&(c.cx, c.cz));
                Some(c)
            },
            _ => None
        }
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

impl Default for ChunkLoader {
    fn default() -> Self { Self::new() }
}