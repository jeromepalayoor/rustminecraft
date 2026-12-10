use crate::biome::biome_at;
use crate::block;
use crate::noise;
use crate::noise::hash;

pub const WIDTH: usize = 16;   // x and z
pub const HEIGHT: usize = 384;  // y
pub const SEA_LEVEL: usize = 60;
pub const SNOW_LEVEL: usize = 140;
pub const RENDER_DISTANCE: i32 = 24;
pub const SEED: u32 = 25627;
pub const SNOW_BAND: u32 = 10;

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
                let h = height_at(wx, wz);
                let info = biome_at(wx, wz).info();
                let surface = if h >= SNOW_LEVEL {
                    block::SNOW
                } else if h + SNOW_BAND as usize > SNOW_LEVEL && (hash(wx, wz, 13761u32.wrapping_mul(SEED)) % SNOW_BAND + SNOW_LEVEL as u32 - SNOW_BAND < h.try_into().unwrap()) {
                    block::SNOW
                } else if (h <= SEA_LEVEL + 2) && info.surface != block::SNOW {
                    block::SAND
                } else {
                    info.surface
                };

                for y in 0..HEIGHT {
                    let id = if y > h {
                        if y <= SEA_LEVEL { block::WATER } else { block::AIR }
                    } else if y == h {
                        surface
                    } else if y + 3 >= h {
                        if surface == block::SNOW {
                            block::SNOW
                        } else {
                            info.filler
                        }
                    } else {
                        block::STONE
                    };
                    chunk.set(x, y, z, id);
                }
                
                
                if surface == block::SAND && h > SEA_LEVEL {
                    if hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 1000 <= 5 {
                        let i = hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 3;
                        for idx in 1..=i+1 {
                            chunk.set(x, h + idx as usize, z, block::CACTUS);
                        }
                    }
                }
            }
        }

        for x in 2..WIDTH - 2 {
            for z in 2..WIDTH - 2 {
                let wx = cx * WIDTH as i32 + x as i32;
                let wz = cz * WIDTH as i32 + z as i32;
                let info = biome_at(wx, wz).info();
                if hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 1000 >= info.tree_chance {
                    continue;
                }
                let h = height_at(wx, wz);
                if chunk.get(x as i32, h as i32, z as i32) != block::GRASS {
                    continue;
                }
                let top = h + info.tree_height + (hash(wx, wz, 99120u32.wrapping_mul(SEED)) % 4) as usize;
                for tx in x - 2..=x + 2 {
                    for tz in z - 2..=z + 2 {
                        for ty in top - 2..=top + 2 {
                            if chunk.get(tx as i32, ty as i32, tz as i32) == block::AIR {
                                chunk.set(tx, ty, tz, block::LEAVES);
                            }
                        }
                    }
                }
                for ty in h + 1..top {
                    chunk.set(x, ty, z, block::LOG);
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
    let n = noise::fbm(wx as f32 * 0.005, wz as f32 * 0.005, 256249u32.wrapping_mul(SEED), 5);
    let h = 70.0 + 50.0 * n + 2500.0 * (n - 0.08).max(0.0).powi(2);
    h.min(320.0) as usize
}