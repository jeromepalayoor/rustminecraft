use crate::block;
use crate::noise;

pub const WIDTH: usize = 16;   // x and z
pub const HEIGHT: usize = 256;  // y

pub struct Chunk {
    blocks: Vec<block::BlockId>,
    pub cx: i32,
    pub cz: i32,
}

impl Chunk {
    pub fn new(cx: i32, cz: i32) -> Self {
        let blocks: Vec<block::BlockId> = vec![block::AIR; WIDTH * HEIGHT * WIDTH];
        let mut chunk = Chunk { blocks, cx, cz };
        for x in 0..WIDTH {
            for z in 0..WIDTH {
                let wx = cx * WIDTH as i32 + x as i32;
                let wz = cz * WIDTH as i32 + z as i32;
                let h: usize = height_at(wx, wz);
                for y in 0..HEIGHT {
                    if y == h {
                        chunk.set(x, y, z, block::GRASS);
                    } else if (y >= h - 3) && (y < h) {
                        chunk.set(x, y, z, block::DIRT);
                    } else if y < h {
                        chunk.set(x, y, z, block::STONE);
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

fn height_at(wx: i32, wz: i32) -> usize {
    let n = noise::fbm(wx as f32 * 0.01, wz as f32 * 0.01, 1337, 4);
    (60.0 + n * 50.0) as usize
}