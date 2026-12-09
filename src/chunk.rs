use crate::block;

pub const WIDTH: usize = 16;   // x and z
pub const HEIGHT: usize = 32;  // y

pub struct Chunk {
    blocks: Vec<block::BlockId>,
}

impl Chunk {
    pub fn new() -> Self {
        let blocks: Vec<block::BlockId> = vec![block::AIR; WIDTH * HEIGHT * WIDTH];
        let mut chunk = Chunk { blocks };
        for x in 0..WIDTH {
            for z in 0..WIDTH {
                for y in 0..HEIGHT {
                    match y {
                        0..12 => chunk.set(x, y, z, block::STONE),
                        12..15 => chunk.set(x, y, z, block::DIRT),
                        15 => chunk.set(x, y, z, block::GRASS),
                        _ => continue
                    }
                }
            }
        }
        chunk
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> block::BlockId {
        if (x < 0) || (x >= WIDTH as i32) || (z < 0) || (z >= WIDTH as i32) || (y < 0) || (y >= HEIGHT as i32) {
            return block::AIR
        }
        let idx: usize  = index(x as usize, y as usize, z as usize);
        self.blocks[idx]
    }

    pub fn set(&mut self, x: usize, y: usize, z: usize, id: block::BlockId) {
        let idx: usize  = index(x, y, z);
        self.blocks[idx] = id;
    }
}

fn index(x: usize, y: usize, z: usize) -> usize {
    x + z * WIDTH + y * WIDTH * WIDTH
}