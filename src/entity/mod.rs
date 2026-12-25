use glam::{Vec2, Vec3};

pub mod physics;
pub mod player;
pub mod model;

pub struct Entity {
    pub kind: EntityKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub size: Vec2,
    pub age: f32,
    pub on_ground: bool,
}

impl Entity {
    pub fn new(kind: EntityKind, position: Vec3, size: Vec2) -> Entity {
        Self { kind,
            position,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            size,
            age: 0.0,
            on_ground: true
        }
    }
}

pub enum EntityKind {
    Player { is_flying: bool },
    Tnt { fuse: f32 },
}