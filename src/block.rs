#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BlockId(pub u16);

pub const AIR: BlockId = BlockId(0);
pub const STONE: BlockId = BlockId(1);
pub const DIRT: BlockId = BlockId(2);
pub const GRASS: BlockId = BlockId(3);
pub const WATER: BlockId = BlockId(4);
pub const SAND: BlockId = BlockId(5);
pub const SNOW: BlockId = BlockId(6);

pub struct BlockInfo {
    pub name: &'static str,
    pub colour: [f32; 3],
    pub solid: bool,
}

pub struct Blocks {
    infos: Vec<BlockInfo>,
}

impl Default for Blocks {
    fn default() -> Self { Self::new() }
}

impl Blocks {
    pub fn new() -> Self {
        let mut infos = Vec::new();
        infos.push(BlockInfo { name: "air", colour: [0.0, 0.0, 0.0], solid: false });
        infos.push(BlockInfo { name: "stone", colour: [0.5, 0.5, 0.5], solid: true });
        infos.push(BlockInfo { name: "dirt", colour: [0.4, 0.27, 0.15], solid: true });
        infos.push(BlockInfo { name: "grass", colour: [0.13, 0.5, 0.17], solid: true });
        infos.push(BlockInfo { name: "water", colour: [0.03, 0.15, 0.50], solid: true });
        infos.push(BlockInfo { name: "sand", colour: [0.55, 0.47, 0.25], solid: true });
        infos.push(BlockInfo { name: "snow", colour: [0.85, 0.88, 0.92], solid: true });
        Self { infos }
    }

    pub fn get(&self, id: BlockId) -> &BlockInfo {
        &self.infos[id.0 as usize]
    }
}

