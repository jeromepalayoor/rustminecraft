use crate::world::biome::Biome;
use crate::world::biome::biome_at;
use crate::world::biome::surface_at;
use crate::world::block;
use crate::world::block::BlockId;
use crate::world::noise;
use crate::world::noise::hash;
use crate::world::noise::noise3d;
use crate::world::terrain::relief_at;
use crate::world::terrain::smoothstep;
use crate::world::tree::TREE_RADIUS;
use crate::world::tree::tree_at;
use crate::world::tree::tree_blocks;

pub const WIDTH: usize = 16;   // x and z
pub const HEIGHT: usize = 384;  // y
pub const SEA_LEVEL: usize = 60;
pub const SNOW_LEVEL: usize = 230;
pub const RENDER_DISTANCE: i32 = 16;
pub const SEED: u32 = 32735783;
pub const SNOW_BAND: u32 = 10;

#[derive(Clone)]
pub struct Chunk {
    blocks: Vec<block::BlockId>,
    pub cx: i32,
    pub cz: i32,
    pub safe: [[u16; WIDTH]; WIDTH],
}

impl Chunk {
    pub fn new(cx: i32, cz: i32) -> Self {
        const R: usize = 6;
        const N: usize = WIDTH + 2 * R;

        let mut height_grid = [[0usize; N]; N];
        let mut relief_grid = [[0f32; N]; N];
        for gx in 0..N {
            for gz in 0..N {
                let wx = cx * WIDTH as i32 + gx as i32 - R as i32;
                let wz = cz * WIDTH as i32 + gz as i32 - R as i32;
                relief_grid[gx][gz] = relief_at(wx, wz);
                height_grid[gx][gz] = height_at(wx, wz, relief_grid[gx][gz]);
            }
        }

        let mut safe = [[0usize; WIDTH]; WIDTH];
        for x in 0..WIDTH {
            for z in 0..WIDTH {
                let mut lowest = usize::MAX;
                for dx in 0..=2 * R {
                    for dz in 0..=2 * R {
                        lowest = lowest.min(height_grid[x + dx][z + dz]);
                    }
                }
                safe[x][z] = lowest;
            }
        }

        let blocks: Vec<block::BlockId> = vec![block::AIR; WIDTH * HEIGHT * WIDTH];
        let mut safe_small = [[0u16; WIDTH]; WIDTH];
        for x in 0..WIDTH {
            for z in 0..WIDTH {
                safe_small[x][z] = safe[x][z] as u16;
            }
        }
        let mut chunk = Chunk { blocks, cx, cz, safe: safe_small };

        let mut heights = [[0usize; WIDTH]; WIDTH];
        let mut biomes = [[Biome::Plains; WIDTH]; WIDTH];
        let mut reliefs: [[f32; 16]; 16] = [[0f32; WIDTH]; WIDTH];

        for x in 0..WIDTH {
            for z in 0..WIDTH {
                let wx = cx * WIDTH as i32 + x as i32;
                let wz = cz * WIDTH as i32 + z as i32;
                reliefs[x][z] = relief_grid[x + R][z + R];
                heights[x][z] = height_grid[x + R][z + R];
                biomes[x][z] = biome_at(wx, wz);
            }
        }

        for x in 0..WIDTH {
            for z in 0..WIDTH {
                let wx = cx * WIDTH as i32 + x as i32;
                let wz = cz * WIDTH as i32 + z as i32;
                let h = heights[x][z];
                let info = biomes[x][z].info();
                let relief = reliefs[x][z];
                let surface = surface_at(wx, wz, h, relief, biomes[x][z]);

                for y in 0..HEIGHT {
                    let id = if y > h {
                        if y <= SEA_LEVEL {
                            if biomes[x][z] == Biome::Snowy {
                                block::ICE
                            }
                            else {
                                block::WATER
                            }
                        } else {
                            block::AIR
                        }
                    } else if y == h {
                        surface
                    } else if y + 3 >= h {
                        if surface == block::SNOW {
                            block::SNOW
                        } else if surface == block::STONE {
                            block::STONE
                        } else {
                            info.filler
                        }
                    } else if y < 3 {
                        block::STONE
                    } else {
                        if y + 3 < safe[x][z] && noise3d(wx as f32 * 0.08, y as f32 * 0.08, wz as f32 * 0.08, 253345u32.wrapping_mul(SEED)) > 0.1 {
                            block::AIR
                        } else {
                            block::STONE
                        }
                    };
                    chunk.set(x, y, z, id);
                }

                if surface == block::SAND && h > SEA_LEVEL && h < SEA_LEVEL + 20 && biomes[x][z] == Biome::Desert
                    && hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 1000 <= 2 {
                        let i = hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 3;
                        for idx in 1..=i+1 {
                            chunk.set(x, h + idx as usize, z, block::CACTUS);
                        }
                    }
            }
        }

        place_ores(&mut chunk, cx, cz);

        let x0 = cx * WIDTH as i32;
        let z0 = cz * WIDTH as i32;
        let r = TREE_RADIUS as i32;
        for wx in x0 - r..x0 + WIDTH as i32 + r {
            for wz in z0 - r..z0 + WIDTH as i32 + r {
                if let Some(tree) = tree_at(wx, wz) {
                    for (dx, dy, dz, id) in tree_blocks(&tree) {
                        chunk.set_world(tree.wx + dx, tree.base as i32 + dy, tree.wz + dz, id, id == block::LEAVES)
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

    pub fn set_world(&mut self, wx: i32, y: i32, wz: i32, id: block::BlockId, only_air: bool) {
        let lx: i32 = wx - self.cx * WIDTH as i32;
        let lz: i32 = wz - self.cz * WIDTH as i32;
        if (lx < 0) || (lx >= WIDTH as i32) || (lz < 0) || (lz >= WIDTH as i32) || (y < 0) || (y >= HEIGHT as i32) {
            return
        }
        if only_air && self.get(lx, y, lz) != block::AIR {
            return
        }
        self.set(lx as usize, y as usize, lz as usize, id);
    }
}

fn index(x: usize, y: usize, z: usize) -> usize {
    x + z * WIDTH + y * WIDTH * WIDTH
}

pub fn height_at(wx: i32, wz: i32, relief: f32) -> usize {
    let n: f32 = noise::fbm(wx as f32 * 0.0035, wz as f32 * 0.0035, 256249u32.wrapping_mul(SEED), 5);
    let m = noise::fbm(wx as f32 * 0.006, wz as f32 * 0.006, 777555u32.wrapping_mul(SEED), 4);
    let k = noise::fbm(wx as f32 * 0.03, wz as f32 * 0.03, 555123u32.wrapping_mul(SEED), 3);
    let base: f32 = 70.0 + 50.0 * n;
    let s = smoothstep((n + 0.3) / 0.8);
    let ridge = (1.0 - m.abs() / 0.35).clamp(0.0, 1.0);
    let c = (1.0 - k.abs() * 2.0).clamp(0.0, 1.0);
    let crags = c * c;
    let mountain = 120.0 + 170.0 * s + 60.0 * ridge * ridge;
    let h: f32 = base + (mountain - base) * relief + crags * 35.0 * relief;
    h as usize
}

fn place_veins(chunk: &mut Chunk, cx: i32, cz: i32, seed: u32, count: u32, y_min: u32, y_max: u32, size: u32, ore: BlockId) {
    for i in 0..count {
        let s = seed.wrapping_add(i * 100);
        let mut x = (hash(cx, cz, s) % 16) as i32;
        let mut z = (hash(cx, cz, s.wrapping_add(1)) % 16) as i32;
        let r1 = hash(cx, cz, s.wrapping_add(2)) % (y_max - y_min);
        let r2 = hash(cx, cz, s.wrapping_add(3)) % (y_max - y_min);
        let mut y = (y_min + (r1 + r2) / 2) as i32;

        for step in 0..size {
            if chunk.get(x, y, z) == block::STONE {
                chunk.set(x as usize, y as usize, z as usize, ore);
            }
            match hash(x + y, z, s.wrapping_add(10 + step)) % 6 {
                0 => x += 1,
                1 => x -= 1,
                2 => z += 1,
                3 => z -= 1,
                4 => y += 1,
                _ => y -= 1,
            }
            if x < 0 || x >= WIDTH as i32 || z < 0 || z >= WIDTH as i32 || y < 1 || y >= HEIGHT as i32 {
                break;
            }
        }
    }
}

fn place_ores(chunk: &mut Chunk, cx: i32, cz: i32) {
    place_veins(chunk, cx, cz, 753725u32.wrapping_mul(SEED), 50, 5, HEIGHT as u32 - 10, 40, block::DIRT);
    place_veins(chunk, cx, cz, 175753u32.wrapping_mul(SEED), 50, 5, HEIGHT as u32 - 10, 40, block::GRANITE);
    place_veins(chunk, cx, cz, 178765u32.wrapping_mul(SEED), 50, 5, HEIGHT as u32 - 10, 40, block::DIORITE);
    place_veins(chunk, cx, cz, 234567u32.wrapping_mul(SEED), 50, 5, HEIGHT as u32 - 10, 40, block::ANDESITE);
    place_veins(chunk, cx, cz, 416461u32.wrapping_mul(SEED), 20, 5, 120, 8, block::COAL);
    place_veins(chunk, cx, cz, 486551u32.wrapping_mul(SEED), 10, 5, 60, 6, block::IRON);
}