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
        }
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
            let a: Vec3 = p[FACES[f][0]];
            let b: Vec3 = p[FACES[f][1]];
            let c: Vec3 = p[FACES[f][2]];
            let d: Vec3 = p[FACES[f][3]];
            let s: f32 = SHADES[f];
            let uv: [f32; 4] = cuboid.faces[f];
            out.push(EntityVertex {
                position: [a.x, a.y, a.z],
                uv: [uv[0], uv[1]],
                shade: s,
            });
            out.push(EntityVertex {
                position: [b.x, b.y, b.z],
                uv: [uv[2], uv[1]],
                shade: s,
            });
            out.push(EntityVertex {
                position: [c.x, c.y, c.z],
                uv: [uv[0], uv[3]],
                shade: s,
            });
            out.push(EntityVertex {
                position: [c.x, c.y, c.z],
                uv: [uv[0], uv[3]],
                shade: s,
            });
            out.push(EntityVertex {
                position: [b.x, b.y, b.z],
                uv: [uv[2], uv[1]],
                shade: s,
            });
            out.push(EntityVertex {
                position: [d.x, d.y, d.z],
                uv: [uv[2], uv[3]],
                shade: s,
            });
        }
    }
}