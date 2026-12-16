use crate::{world::biome::{biome_at, surface_at}, world::block, world::chunk::{SEED, height_at}, world::noise::hash, world::terrain::relief_at};

pub const MAX_TREE_CHANCE: u32 = 50;
pub const TREE_RADIUS: u32 = 6;

pub struct Tree {
    pub wx: i32,
    pub wz: i32,
    pub base: usize,
    pub kind: TreeKind,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TreeKind {
    Oak,
    Birch,
    BirchTall,
}

pub fn tree_at(wx: i32, wz: i32) -> Option<Tree> {
    let roll = hash(wx, wz, 1613165u32.wrapping_mul(SEED)) % 1000;
    if roll >= MAX_TREE_CHANCE {
        return None
    }
    let biome = biome_at(wx, wz);
    if roll >= biome.info().tree_chance {
        return None
    }
    let relief = relief_at(wx, wz);
    let base = height_at(wx, wz, relief);
    let sf = surface_at(wx, wz, base, relief, biome);
    if sf != block::GRASS {
        return None
    }
    let mut total: u32 = 0;
    for (_, v) in biome.info().trees {
        total += v;
    }
    if total == 0 {
        return None
    }
    let mut r = hash(wx, wz, 8426271u32.wrapping_mul(SEED)) % total;
    let mut kind: TreeKind = biome.info().trees[0].0;
    for (tk, v) in biome.info().trees {
        if r < *v {
            kind = *tk;
            break
        }
        r -= v;
    } 
    Some(Tree { wx, wz, base, kind })
}

pub fn tree_blocks(tree: &Tree) -> Vec<(i32, i32, i32, block::BlockId)> {
    match tree.kind {
        TreeKind::Oak => {oak_tree(tree.wx, tree.wz)},
        TreeKind::Birch => {birch_tree(tree.wx, tree.wz)},
        TreeKind::BirchTall => {birch_tall_tree(tree.wx, tree.wz)},
    }
}

pub fn oak_tree(wx: i32, wz: i32) -> Vec<(i32, i32, i32, block::BlockId)> {
    let mut tree_block: Vec<(i32, i32, i32, block::BlockId)> = Vec::new();
    let h: i32 = 4 + (hash(wx, wz, 6156811u32.wrapping_mul(SEED)) % 4) as i32;
    for tx in -2..=2 {
        for tz in -2..=2 {
            tree_block.push((tx, h-2, tz, block::LEAVES));
            tree_block.push((tx, h-1, tz, block::LEAVES));
        }
    }
    for tx in -1..=1 {
        for tz in -1..=1 {
            tree_block.push((tx, h, tz, block::LEAVES));
        }
    }
    tree_block.push((-1, h+1, 0, block::LEAVES));
    tree_block.push((1, h+1, 0, block::LEAVES));
    tree_block.push((0, h+1, 1, block::LEAVES));
    tree_block.push((0, h+1, -1, block::LEAVES));
    tree_block.push((0, h+1, 0, block::LEAVES));
    for ty in 1..h {
        tree_block.push((0, ty, 0, block::OAK_LOG));
    }
    tree_block
}

pub fn birch_tree(wx: i32, wz: i32) -> Vec<(i32, i32, i32, block::BlockId)> {
    let mut tree_block: Vec<(i32, i32, i32, block::BlockId)> = Vec::new();
    let h: i32 = 5 + (hash(wx, wz, 6156811u32.wrapping_mul(SEED)) % 4) as i32;
    for tx in -2..=2 {
        for tz in -2..=2 {
            tree_block.push((tx, h-2, tz, block::LEAVES));
            tree_block.push((tx, h-1, tz, block::LEAVES));
        }
    }
    for tx in -1..=1 {
        for tz in -1..=1 {
            tree_block.push((tx, h, tz, block::LEAVES));
        }
    }
    tree_block.push((-1, h+1, 0, block::LEAVES));
    tree_block.push((1, h+1, 0, block::LEAVES));
    tree_block.push((0, h+1, 1, block::LEAVES));
    tree_block.push((0, h+1, -1, block::LEAVES));
    tree_block.push((0, h+1, 0, block::LEAVES));
    for ty in 1..h {
        tree_block.push((0, ty, 0, block::BIRCH_LOG));
    }
    tree_block
}

pub fn birch_tall_tree(wx: i32, wz: i32) -> Vec<(i32, i32, i32, block::BlockId)> {
    let mut tree_block: Vec<(i32, i32, i32, block::BlockId)> = Vec::new();
    let h: i32 = 10 + (hash(wx, wz, 6156811u32.wrapping_mul(SEED)) % 4) as i32;
    for tx in -2..=2 {
        for tz in -2..=2 {
            tree_block.push((tx, h-2, tz, block::LEAVES));
            tree_block.push((tx, h-1, tz, block::LEAVES));
        }
    }
    for tx in -1..=1 {
        for tz in -1..=1 {
            tree_block.push((tx, h, tz, block::LEAVES));
        }
    }
    tree_block.push((-1, h+1, 0, block::LEAVES));
    tree_block.push((1, h+1, 0, block::LEAVES));
    tree_block.push((0, h+1, 1, block::LEAVES));
    tree_block.push((0, h+1, -1, block::LEAVES));
    tree_block.push((0, h+1, 0, block::LEAVES));
    for ty in 1..h {
        tree_block.push((0, ty, 0, block::BIRCH_LOG));
    }
    tree_block
}