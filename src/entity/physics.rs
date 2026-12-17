use glam::{Vec2, Vec3};

use crate::{entity::{Entity, EntityKind}, world::{World, block::Blocks}};

const GRAVITY: f32 = 30.0;

pub fn collides(pos: Vec3, world: &World, blocks: &Blocks, size: Vec2) -> bool{
    let min_x: i32 = (pos.x - size.x / 2.0).floor() as i32;
    let min_y: i32 = pos.y.floor() as i32;
    let min_z: i32 = (pos.z - size.x / 2.0).floor() as i32;
    let max_x: i32 = (pos.x + size.x / 2.0 - 0.001).floor() as i32;
    let max_y: i32 = (pos.y + size.y - 0.001).floor() as i32;
    let max_z: i32 = (pos.z + size.x / 2.0 - 0.001).floor() as i32;
    for x in min_x..=max_x {
        for z in min_z..=max_z {
            for y in min_y..=max_y {
                let block = blocks.get(world.get_block(x, y, z));
                if block.collidable {
                    return true;
                }
            }
        }
    }
    false
}

pub fn move_and_collide(entity: &mut Entity, world: &World, blocks: &Blocks, dt: f32) {
    if !matches!(entity.kind, EntityKind::Player { is_flying: true }) {
        entity.velocity.y -= GRAVITY * dt;
    }
    let mut new_pos: Vec3 = entity.position;
    new_pos.y += entity.velocity.y * dt;
    if collides(new_pos, world, blocks, entity.size) {
        if entity.velocity.y < 0.0 {
            entity.velocity.y = 0.0;
            entity.on_ground = true;
        } else {
            entity.velocity.y = 0.0;
        }
    } else {
        entity.on_ground = false;
        entity.position.y = new_pos.y;
    }
    let mut new_pos = entity.position;
    new_pos.x += entity.velocity.x * dt;
    if collides(new_pos, world, blocks, entity.size) {
        entity.velocity.x = 0.0;
    } else {
        entity.position.x = new_pos.x;
    }
    let mut new_pos = entity.position;
    new_pos.z += entity.velocity.z * dt;
    if collides(new_pos, world, blocks, entity.size) {
        entity.velocity.z = 0.0;
    } else {
        entity.position.z = new_pos.z;
    }
}