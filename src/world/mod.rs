pub mod biome;
pub mod block;
pub mod chunk;
pub mod chunk_loader;
pub mod noise;
pub mod terrain;
pub mod tree;

use std::{collections::HashMap, sync::Arc};

use crate::world::{block::BlockId, chunk::{Chunk, HEIGHT, WIDTH}};

#[derive(Default)]
pub struct World {
    pub chunks: HashMap<(i32, i32), Arc<Chunk>>,
}

impl World {
    pub fn new() -> World {
        let chunks: HashMap<(i32, i32), Arc<Chunk>> = HashMap::new();
        Self {chunks}
    }

    pub fn add_chunk(&mut self, chunk: Chunk, cx: i32, cz: i32) {
        self.chunks.insert((cx, cz), Arc::new(chunk));
    }

    pub fn get_chunk(&self, cx: i32, cz: i32) -> Option<&Arc<Chunk>>{
        self.chunks.get(&(cx, cz))
    }

    pub fn neighbourhood(&self, cx: i32, cz: i32) -> Option<[&Arc<Chunk>; 9]> {
        let g = |dx: i32, dz: i32| self.get_chunk(cx + dx, cz + dz);
        Some([
            g(-1, -1)?, g(0, -1)?, g(1, -1)?,
            g(-1,  0)?, g(0,  0)?, g(1,  0)?,
            g(-1,  1)?, g(0,  1)?, g(1,  1)?,
        ])
    }

    pub fn remove_chunk(&mut self, cx: i32, cz: i32) {
        self.chunks.remove(&(cx, cz));
    }

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> BlockId {
        let cx = wx.div_euclid(WIDTH as i32);
        let cz = wz.div_euclid(WIDTH as i32);
        let lx = wx.rem_euclid(WIDTH as i32);
        let lz = wz.rem_euclid(WIDTH as i32);
        match self.chunks.get(&(cx, cz)) {
            Some(chunk) => chunk.get(lx, wy, lz),
            None => block::AIR,
        }
    }

    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, id: BlockId) {
        let cx = wx.div_euclid(WIDTH as i32);
        let cz = wz.div_euclid(WIDTH as i32);
        let lx = wx.rem_euclid(WIDTH as i32);
        let lz = wz.rem_euclid(WIDTH as i32);
        if let Some(chunk) = self.chunks.get_mut(&(cx, cz)) {
            if wy < 0 || wy >= HEIGHT as i32 {
                return;
            }
            Arc::make_mut(chunk).set(lx as usize, wy as usize, lz as usize, id);
        }
    }
}