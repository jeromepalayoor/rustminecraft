use std::collections::HashMap;

use crate::{block::{self, BlockId}, chunk::{Chunk, WIDTH}};

#[derive(Default)]
pub struct World {
    pub chunks: HashMap<(i32, i32),Chunk>,
}

impl World {
    pub fn new() -> World {
        let chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        Self {chunks}
    }

    pub fn add_chunk(&mut self, chunk: Chunk, cx: i32, cz: i32) {
        self.chunks.insert((cx, cz), chunk);
    }

    pub fn get_chunk(&self, cx: i32, cz: i32) -> Option<&Chunk>{
        self.chunks.get(&(cx, cz))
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

    pub fn remove_chunk(&mut self, cx: i32, cz: i32) {
        self.chunks.remove(&(cx, cz));
    }
}