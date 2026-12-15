use std::{collections::HashSet, sync::{Arc, mpsc}, thread};

use crate::{world::block::Blocks, world::chunk::Chunk, render::mesher, render::vertex::Vertex};

pub struct MeshRequest {
    pub cx: i32,
    pub cz: i32,
    pub chunk: Arc<Chunk>,
    pub pos_x: Arc<Chunk>,
    pub neg_x: Arc<Chunk>,
    pub pos_z: Arc<Chunk>,
    pub neg_z: Arc<Chunk>
}

pub struct MeshResult {
    pub cx: i32,
    pub cz: i32,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub water_v: Vec<Vertex>,
    pub water_i: Vec<u32>,
}

pub struct MeshLoader {
    request_tx: mpsc::Sender<MeshRequest>,
    result_rx: mpsc::Receiver<MeshResult>,
    pending: HashSet<(i32, i32)>,
}

impl MeshLoader {
    pub fn new(blocks: Blocks) -> MeshLoader {
        let (request_tx, request_rx) = mpsc::channel::<MeshRequest>();
        let (result_tx, result_rx) = mpsc::channel::<MeshResult>();
        thread::spawn(move || {
            for r in request_rx {
                let (vertices, indices, water_v, water_i) =
                    mesher::build_mesh(&r.chunk, &r.pos_x, &r.neg_x, &r.pos_z, &r.neg_z, &blocks);
                let result = MeshResult { cx: r.cx, cz: r.cz, vertices, indices, water_v, water_i };
                if result_tx.send(result).is_err() { break; }
            }
        });

        let pending = HashSet::new();

        MeshLoader { request_tx, result_rx, pending }
    }

    pub fn request(&mut self, req: MeshRequest) {
        if !self.pending.contains(&(req.cx, req.cz)) {
            self.pending.insert((req.cx, req.cz));
            let _ = self.request_tx.send(req);
        }
    }

    pub fn poll(&mut self) -> Option<MeshResult> {
        match self.result_rx.try_recv() {
            Ok(r) => {
                self.pending.remove(&(r.cx, r.cz));
                Some(r)
            },
            _ => None
        }
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}