use crate::textures::Atlas;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlockId(pub u16);

pub const AIR: BlockId = BlockId(0);
pub const STONE: BlockId = BlockId(1);
pub const DIRT: BlockId = BlockId(2);
pub const GRASS: BlockId = BlockId(3);
pub const WATER: BlockId = BlockId(4);
pub const SAND: BlockId = BlockId(5);
pub const SNOW: BlockId = BlockId(6);
pub const LOG: BlockId = BlockId(7);
pub const LEAVES: BlockId = BlockId(8);
pub const CACTUS: BlockId = BlockId(9);
pub const ICE: BlockId = BlockId(10);

pub const HOTBAR: [BlockId; 9] = [GRASS, DIRT, STONE, SAND, SNOW, LOG, LEAVES, CACTUS, ICE];

#[allow(dead_code)]
pub struct BlockInfo {
    pub name: &'static str,
    pub solid: bool,
    pub collidable: bool,
    pub top: [f32; 4],
    pub side: [f32; 4],
    pub bottom: [f32; 4],
}

#[derive(Default)]
pub struct Blocks {
    infos: Vec<BlockInfo>,
}

impl Blocks {
    pub fn new(atlas: &Atlas) -> Self {
        let tex = |name: &str| atlas.uvs[name];
        let mut infos = Vec::new();
        infos.push(BlockInfo { name: "air", solid: false, collidable: false, top: [0.0; 4], side: [0.0; 4], bottom: [0.0; 4] });
        infos.push(BlockInfo { name: "stone", solid: true, collidable: true, top: tex("stone"), side: tex("stone"), bottom: tex("stone") });
        infos.push(BlockInfo { name: "dirt", solid: true, collidable: true, top: tex("dirt"), side: tex("dirt"), bottom: tex("dirt") });
        infos.push(BlockInfo { name: "grass", solid: true, collidable: true, top: tex("grass_top"), side: tex("grass_side"), bottom: tex("dirt") });
        infos.push(BlockInfo { name: "water", solid: true, collidable: false, top: tex("water"), side: tex("water"), bottom: tex("water") });
        infos.push(BlockInfo { name: "sand", solid: true, collidable: true, top: tex("sand"), side: tex("sand"), bottom: tex("sand") });
        infos.push(BlockInfo { name: "snow", solid: true, collidable: true, top: tex("snow"), side: tex("snow"), bottom: tex("snow") });
        infos.push(BlockInfo { name: "log", solid: true, collidable: true, top: tex("log_top"), side: tex("log"), bottom: tex("log_top") });
        infos.push(BlockInfo { name: "leaves", solid: true, collidable: true, top: tex("leaves"), side: tex("leaves"), bottom: tex("leaves") });
        infos.push(BlockInfo { name: "cactus", solid: true, collidable: true, top: tex("cactus_top"), side: tex("cactus"), bottom: tex("cactus_top") });
        infos.push(BlockInfo { name: "ice", solid: true, collidable: true, top: tex("ice"), side: tex("ice"), bottom: tex("ice") });
        Self { infos }
    }

    pub fn get(&self, id: BlockId) -> &BlockInfo {
        &self.infos[id.0 as usize]
    }
}

