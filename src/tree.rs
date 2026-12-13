use crate::{biome::{biome_at, surface_at}, block, chunk::{SEED, height_at}, noise::hash, terrain::relief_at};

pub const MAX_TREE_CHANCE: u32 = 50;
pub const TREE_RADIUS: u32 = 6;

pub struct Tree {
    pub wx: i32,
    pub wz: i32,
    pub base: usize,
    pub top: usize,
}

pub fn tree_at(wx: i32, wz: i32) -> Option<Tree> {
    let roll = hash(wx, wz, 123000u32.wrapping_mul(SEED)) % 1000;
    if roll >= MAX_TREE_CHANCE {
        return None
    }
    let biome = biome_at(wx, wz);
    if roll >= biome.info().tree_chance {
        return None
    }
    let relief = relief_at(wx, wz);
    let h = height_at(wx, wz, relief);
    let sf = surface_at(wx, wz, h, relief, biome);
    if sf != block::GRASS {
        return None
    }
    let top = h + biome.info().tree_height + (hash(wx, wz, 99120u32.wrapping_mul(SEED)) % 4) as usize;
    Some(Tree { wx, wz, base: h, top })
}

pub fn tree_blocks(tree: &Tree) -> Vec<(i32, i32, i32, block::BlockId)> {
    let mut tree_block: Vec<(i32, i32, i32, block::BlockId)> = Vec::new();
    let h: i32 = (tree.top - tree.base) as i32;
    for tx in -2..=2 {
        for tz in -2..=2 {
            for ty in h-2..=h+2 {
                tree_block.push((tx, ty as i32, tz, block::LEAVES));
            }
        }
    }
    for ty in 1..h {
        tree_block.push((0, ty, 0, block::LOG));
    }
    tree_block
}