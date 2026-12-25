use glam::Vec3;

use crate::{entity::{Entity, EntityKind}, render::vertex::EntityVertex, world::block::{self, Blocks}};

const FACES: [[usize; 4]; 6] = [
    [0, 1, 2, 3],
    [4, 5, 6, 7],
    [0, 1, 4, 5],
    [2, 3, 6, 7],
    [0, 2, 4, 6],
    [1, 3, 5, 7],
];

const UVS: [[[usize; 2]; 4]; 6] = [
    [[0, 1], [1, 1], [0, 0], [1, 0]],
    [[1, 1], [0, 1], [1, 0], [0, 0]],
    [[0, 0], [1, 0], [0, 1], [1, 1]],
    [[0, 0], [1, 0], [0, 1], [1, 1]],
    [[1, 1], [1, 0], [0, 1], [0, 0]],
    [[0, 1], [0, 0], [1, 1], [1, 0]],
];

const SHADES: [f32; 6] = [0.6, 0.6, 0.5, 1.0, 0.8, 0.8];

pub struct Cuboid {
    pub offset: Vec3,
    pub size: Vec3,
    pub faces: [[f32; 4]; 6],
}

pub fn model(kind: &EntityKind, blocks: &Blocks) -> Vec<Cuboid> {
    match kind {
        EntityKind::Player { .. } => {
            vec!(Cuboid {
                offset: Vec3 { x: -0.3, y: 0.0, z: -0.3 },
                size: Vec3 { x: 0.6, y: 1.8, z: 0.6 },
                faces: [blocks.get(block::STONE).side; 6] })
        },
        EntityKind::Tnt { .. } => {
            let tnt = blocks.get(block::TNT);
            vec!(Cuboid {
                offset: Vec3 { x: -0.49, y: 0.0, z: -0.49 },
                size: Vec3 { x: 0.98, y: 0.98, z: 0.98 },
                faces: [
                    tnt.side,
                    tnt.side,
                    tnt.bottom,
                    tnt.top,
                    tnt.side,
                    tnt.side
                ] })
        },
    }
}

pub fn mesh(entity: &Entity, cuboids: &[Cuboid], out: &mut Vec<EntityVertex>) {
    for cuboid in cuboids {
        let lo: Vec3 = cuboid.offset;
        let hi: Vec3 = cuboid.offset + cuboid.size;
        let p: [Vec3; 8] = [
            Vec3::new( lo.x, lo.y, lo.z ) + entity.position ,
            Vec3::new( lo.x, lo.y, hi.z ) + entity.position ,
            Vec3::new( lo.x, hi.y, lo.z ) + entity.position ,
            Vec3::new( lo.x, hi.y, hi.z ) + entity.position ,
            Vec3::new( hi.x, lo.y, lo.z ) + entity.position ,
            Vec3::new( hi.x, lo.y, hi.z ) + entity.position ,
            Vec3::new( hi.x, hi.y, lo.z ) + entity.position ,
            Vec3::new( hi.x, hi.y, hi.z ) + entity.position ,
        ];
        for f in 0..6 {
            let rect = cuboid.faces[f];
            for k in [0, 1, 2, 2, 1, 3] {
                let corner = p[FACES[f][k]];
                let [ui, vi] = UVS[f][k];
                let u = if ui == 0 { rect[0] } else { rect[2] };
                let v = if vi == 0 { rect[1] } else { rect[3] };
                out.push(EntityVertex { position: corner.to_array(), uv: [u, v], shade: SHADES[f] });
            }
        }
    }
}