use crate::world::block::{self, BlockId};
use crate::world::chunk::{SEA_LEVEL, SEED, SNOW_BAND, SNOW_LEVEL};
use crate::world::noise::{fbm, hash};
use crate::world::tree::TreeKind;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Biome {
    Plains,
    Forest,
    Jungle,
    Desert,
    Snowy,
}

pub struct BiomeInfo {
    pub surface: BlockId,
    pub filler: BlockId,
    pub tree_chance: u32,
    pub trees: &'static [(TreeKind, u32)],
}

impl Biome {
    pub fn info(self) -> BiomeInfo {
        match self {
            Biome::Plains => BiomeInfo { surface: block::GRASS, filler: block::DIRT, tree_chance: 5,  trees: &[(TreeKind::Oak, 1)] },
            Biome::Forest => BiomeInfo { surface: block::GRASS, filler: block::DIRT, tree_chance: 30, trees: &[(TreeKind::Oak, 3), (TreeKind::Birch, 1), (TreeKind::BirchTall, 1)] },
            Biome::Jungle => BiomeInfo { surface: block::GRASS, filler: block::DIRT, tree_chance: 50, trees: &[(TreeKind::Oak, 1)] },
            Biome::Desert => BiomeInfo { surface: block::SAND,  filler: block::SAND, tree_chance: 0,  trees: &[] },
            Biome::Snowy  => BiomeInfo { surface: block::SNOW,  filler: block::SNOW, tree_chance: 0,  trees: &[] },
        }
    }
}

pub fn biome_at(wx: i32, wz: i32) -> Biome {
    let temperature = fbm(wx as f32 * 0.0005, wz as f32 * 0.0005, 8725524, 3);
    let humidity = fbm(wx as f32 * 0.0005, wz as f32 * 0.0005, 3241478, 3);
    if temperature < -0.12 {
        Biome::Snowy
    } else if temperature > 0.12 {
        if humidity < 0.0 { Biome::Desert } else { Biome::Jungle }
    } else if humidity < 0.0 {
        Biome::Plains
    } else {
        Biome::Forest
    }
}

pub fn surface_at(wx: i32, wz: i32, h: usize, relief: f32, biome: Biome) -> block::BlockId {
    if h >= SNOW_LEVEL {
        block::SNOW
    } else if relief > 0.3 && ((hash(wx, wz, 839364u32.wrapping_mul(SEED)) % 100) as f32) / 100.0 < (relief - 0.3) / 0.4 {
        if biome == Biome::Snowy {
            block::SNOW
        } else {
            block::STONE
        }
    } else if h + SNOW_BAND as usize > SNOW_LEVEL && (hash(wx, wz, 13761u32.wrapping_mul(SEED)) % SNOW_BAND + SNOW_LEVEL as u32 - SNOW_BAND < h.try_into().unwrap()) {
        block::SNOW
    } else if (h <= SEA_LEVEL + 2) && biome.info().surface != block::SNOW {
        block::SAND
    } else {
        biome.info().surface
    }
}