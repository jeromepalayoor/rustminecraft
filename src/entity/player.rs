use glam::Vec3;

use crate::{entity::{Entity, EntityKind}, input::Input};

const WALK_SPEED: f32 = 5.0;
const SPRINT_SPEED: f32 = 10.0;
const FLY_SPEED: f32 = 100.0;
const JUMP_SPEED: f32 = 8.7;
const FRICTION: f32 = 10.0;

pub fn update(entity: &mut Entity, input: &Input, yaw: f32, dt: f32) {
    let flying = matches!(entity.kind, EntityKind::Player { is_flying: true });
    let forward: Vec3 = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let right: Vec3 = forward.cross(Vec3::Y);
    let mut dir: Vec3 = Vec3::ZERO;
    let speed: f32 = if flying {FLY_SPEED} else if input.sprint {SPRINT_SPEED} else {WALK_SPEED};
    if input.forward {
        dir += forward;
    }
    if input.back {
        dir -= forward;
    }
    if input.right {
        dir += right;
    }
    if input.left {
        dir -= right;
    }
    if flying {
        entity.velocity.y = 0.0;
        if input.up {
            entity.velocity.y += speed;
        }
        if input.down {
            entity.velocity.y -= speed;
        }
    } else if input.up && entity.on_ground{
        entity.velocity.y =  JUMP_SPEED;
        entity.on_ground = false;
    } 
    let target: Vec3 = dir.normalize_or_zero() * speed;
    entity.velocity.x += (target.x - entity.velocity.x) * (FRICTION * dt).min(1.0);
    entity.velocity.z += (target.z - entity.velocity.z) * (FRICTION * dt).min(1.0);
}