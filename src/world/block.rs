use crate::render::textures::Atlas;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlockId(pub u16);

pub const AIR: BlockId = BlockId(0);
pub const STONE: BlockId = BlockId(1);
pub const DIRT: BlockId = BlockId(2);
pub const GRASS: BlockId = BlockId(3);
pub const WATER: BlockId = BlockId(4);
pub const SAND: BlockId = BlockId(5);
pub const SNOW: BlockId = BlockId(6);
pub const OAK_LOG: BlockId = BlockId(7);
pub const LEAVES: BlockId = BlockId(8);
pub const CACTUS: BlockId = BlockId(9);
pub const ICE: BlockId = BlockId(10);
pub const BIRCH_LOG: BlockId = BlockId(11);
pub const COAL: BlockId = BlockId(12);
pub const IRON: BlockId = BlockId(13);
pub const GRANITE: BlockId = BlockId(14);
pub const DIORITE: BlockId = BlockId(15);
pub const ANDESITE: BlockId = BlockId(16);
pub const GLOWSTONE: BlockId = BlockId(17);
pub const TNT: BlockId = BlockId(18);

pub const HOTBAR: [BlockId; 9] = [GRASS, DIRT, STONE, SAND, SNOW, OAK_LOG, LEAVES, TNT, GLOWSTONE];

#[derive(Clone)]
pub struct BlockInfo {
    pub name: &'static str,
    pub solid: bool,
    pub collidable: bool,
    pub top: [f32; 4],
    pub side: [f32; 4],
    pub bottom: [f32; 4],
    pub transparent: bool,
    pub emit: u8,
    pub random_top: bool,
}

#[derive(Default, Clone)]
pub struct Blocks {
    infos: Vec<BlockInfo>,
}

impl Blocks {
    pub fn new(atlas: &Atlas) -> Self {
        let tex = |name: &str| atlas.uvs[name];
        let mut infos = Vec::new();
        infos.push(BlockInfo { name: "air", solid: false, collidable: false, top: [0.0; 4], side: [0.0; 4], bottom: [0.0; 4], transparent: true, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "stone", solid: true, collidable: true, top: tex("stone"), side: tex("stone"), bottom: tex("stone"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "dirt", solid: true, collidable: true, top: tex("dirt"), side: tex("dirt"), bottom: tex("dirt"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "grass", solid: true, collidable: true, top: tex("grass_top"), side: tex("grass_side"), bottom: tex("dirt"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "water", solid: true, collidable: false, top: tex("water"), side: tex("water"), bottom: tex("water"), transparent: true, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "sand", solid: true, collidable: true, top: tex("sand"), side: tex("sand"), bottom: tex("sand"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "snow", solid: true, collidable: true, top: tex("snow"), side: tex("snow"), bottom: tex("snow"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "oak_log", solid: true, collidable: true, top: tex("oak_log_top"), side: tex("oak_log"), bottom: tex("oak_log_top"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "leaves", solid: true, collidable: true, top: tex("leaves"), side: tex("leaves"), bottom: tex("leaves"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "cactus", solid: true, collidable: true, top: tex("cactus_top"), side: tex("cactus"), bottom: tex("cactus_top"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "ice", solid: true, collidable: true, top: tex("ice"), side: tex("ice"), bottom: tex("ice"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "birch_log", solid: true, collidable: true, top: tex("birch_log_top"), side: tex("birch_log"), bottom: tex("birch_log_top"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "coal", solid: true, collidable: true, top: tex("coal"), side: tex("coal"), bottom: tex("coal"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "iron", solid: true, collidable: true, top: tex("iron"), side: tex("iron"), bottom: tex("iron"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "granite", solid: true, collidable: true, top: tex("granite"), side: tex("granite"), bottom: tex("granite"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "diorite", solid: true, collidable: true, top: tex("diorite"), side: tex("diorite"), bottom: tex("diorite"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "andesite", solid: true, collidable: true, top: tex("andesite"), side: tex("andesite"), bottom: tex("andesite"), transparent: false, emit: 0, random_top: true });
        infos.push(BlockInfo { name: "glowstone", solid: true, collidable: true, top: tex("glowstone"), side: tex("glowstone"), bottom: tex("glowstone"), transparent: false, emit: 15, random_top: true });
        infos.push(BlockInfo { name: "tnt", solid: true, collidable: true, top: tex("tnt_top"), side: tex("tnt_side"), bottom: tex("tnt_bottom"), transparent: false, emit: 0, random_top: false });
        Self { infos }
    }

    pub fn get(&self, id: BlockId) -> &BlockInfo {
        &self.infos[id.0 as usize]
    }
}

pub fn is_solid(id: BlockId, blocks: &Blocks) -> bool {
    blocks.get(id).solid && !blocks.get(id).transparent
}