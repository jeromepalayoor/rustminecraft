use glam::Vec3;

use crate::{block::Blocks, input::Input, world::World};

const GRAVITY: f32 = 30.0;
const FRICTION: f32 = 10.0;
const WALK_SPEED: f32 = 5.0;
const SPRINT_SPEED: f32 = 10.0;
const FLY_SPEED: f32 = 50.0;
const JUMP_SPEED: f32 = 8.7;

#[derive(Default)]
pub struct Player {
    pub position: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub is_flying: bool,
}

impl Player {
    pub fn new() -> Player {
        let position: Vec3 = Vec3::new(720.0, 340.0, -880.0);
        let velocity: Vec3 = Vec3::ZERO;
        let on_ground: bool = true;
        let is_flying: bool = false;
        Self { position, velocity, on_ground, is_flying }
    }

    pub fn update(&mut self, input: &Input, yaw: f32, dt: f32, world: &World, blocks: &Blocks) {
        let mut delta: Vec3 = Vec3::ZERO;
        let forward: Vec3 = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let right: Vec3 = forward.cross(Vec3::Y);
        let mut dir: Vec3 = Vec3::ZERO;
        let up: Vec3 = Vec3::Y;
        let speed: f32 = if self.is_flying {FLY_SPEED} else if input.sprint {SPRINT_SPEED} else {WALK_SPEED};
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
        if self.is_flying {
            self.velocity.y = 0.0;
            if input.up {
                delta += up * speed * dt;
            }
            if input.down {
                delta -= up * speed * dt;
            }
        } 
        else {
            if input.up && self.on_ground{
                self.velocity.y =  JUMP_SPEED;
                self.on_ground = false;
            }
            self.velocity.y -= GRAVITY * dt;
            delta.y += self.velocity.y * dt;
        }
        let target: Vec3 = dir.normalize_or_zero() * speed;
        self.velocity.x += (target.x - self.velocity.x) * (FRICTION * dt).min(1.0);
        self.velocity.z += (target.z - self.velocity.z) * (FRICTION * dt).min(1.0);
        delta.x = self.velocity.x * dt;
        delta.z = self.velocity.z * dt;
        let mut new_pos: Vec3 = self.position;
        new_pos.y += delta.y;
        if check_collide(new_pos, world, blocks) {
            if self.velocity.y < 0.0 {
                self.velocity.y = 0.0;
                self.on_ground = true;
            } else {
                self.velocity.y = 0.0;
            }
        } else {
            self.on_ground = false;
            self.position.y = new_pos.y;
        }
        let mut new_pos = self.position;
        new_pos.x += delta.x;
        if check_collide(new_pos, world, blocks) {
            self.velocity.x = 0.0;
        } else {
            self.position.x = new_pos.x;
        }
        let mut new_pos = self.position;
        new_pos.z += delta.z;
        if check_collide(new_pos, world, blocks) {
            self.velocity.z = 0.0;
        } else {
            self.position.z = new_pos.z;
        }
        // println!("{:?}, {:?}, {:?}", self.position.x.floor(), self.position.y.floor(), self.position.z.floor());
    }
}

pub fn check_collide (pos: Vec3, world: &World, blocks: &Blocks) -> bool{
    let min_x: i32 = (pos.x - 0.3).floor() as i32;
    let min_y: i32 = pos.y.floor() as i32;
    let min_z: i32 = (pos.z - 0.3).floor() as i32;
    let max_x: i32 = (pos.x + 0.3 - 0.001).floor() as i32;
    let max_y: i32 = (pos.y + 1.8 - 0.001).floor() as i32;
    let max_z: i32 = (pos.z + 0.3 - 0.001).floor() as i32;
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