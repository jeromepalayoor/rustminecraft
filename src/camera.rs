use std::f32::consts::PI;
use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3, Vec4};
use crate::block::Blocks;
use crate::chunk::{RENDER_DISTANCE, WIDTH};
use crate::input::Input;
use crate::world::World;

const SENSITIVITY: f32 = 0.002;
const EYE_HEIGHT: f32 = 1.65;
const REACH: f32 = 5.0;

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl Camera {
    pub fn new() -> Camera {
        Self {position: Vec3::new(0.0, 100.0, 40.0), yaw: -PI/2.0, pitch: -PI/4.0}
    }

    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let look = self.forward();
        let view = look_at_mat4(self.position, self.position + look, Vec3::Y);
        let fov_y = 110.0_f32.to_radians();
        let far = RENDER_DISTANCE as f32 * WIDTH as f32 + 100.0;
        let projection = perspective(fov_y, aspect, 0.05, far);
        projection * view
    }

    pub fn update(&mut self,input: &mut &Input, position: Vec3) {
        self.yaw += input.mouse_dx * SENSITIVITY;
        self.pitch = (self.pitch - input.mouse_dy * SENSITIVITY).clamp(-1.5, 1.5);
        self.position = position + Vec3::Y * EYE_HEIGHT;
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(self.pitch.cos() * self.yaw.cos(), self.pitch.sin(), self.pitch.cos() * self.yaw.sin())
    }
}

pub fn raycast(eye: Vec3, dir: Vec3, world: &World, blocks: &Blocks) -> Option<((i32, i32, i32), (i32, i32, i32))> {
    let mut dir = dir;
    if dir.x == 0.0 {
        dir.x = 0.0001;
    }
    if dir.y == 0.0 {
        dir.y = 0.0001;
    }
    if dir.z == 0.0 {
        dir.z = 0.0001;
    }
    let mut block_x: i32 = eye.x.floor() as i32;
    let step_x: i32 = if dir.x > 0.0 {1} else {-1};
    let mut t_max_x: f32 =  if dir.x > 0.0 {(block_x as f32 + 1.0 - eye.x) / dir.x} else {(block_x as f32 - eye.x) / dir.x};
    let t_delta_x: f32 = (1.0 / dir.x).abs();
    let mut block_y: i32 = eye.y.floor() as i32;
    let step_y: i32 = if dir.y > 0.0 {1} else {-1};
    let mut t_max_y: f32 =  if dir.y > 0.0 {(block_y as f32 + 1.0 - eye.y) / dir.y} else {(block_y as f32 - eye.y) / dir.y};
    let t_delta_y: f32 = (1.0 / dir.y).abs();
    let mut block_z: i32 = eye.z.floor() as i32;
    let step_z: i32 = if dir.z > 0.0 {1} else {-1};
    let mut t_max_z: f32 =  if dir.z > 0.0 {(block_z as f32 + 1.0 - eye.z) / dir.z} else {(block_z as f32 - eye.z) / dir.z};
    let t_delta_z: f32 = (1.0 / dir.z).abs();
    let mut prev = (block_x, block_y, block_z);
    let mut t: f32;
    loop {
        if t_max_x < t_max_y && t_max_x < t_max_z {
            block_x += step_x;
            t = t_max_x;
            t_max_x += t_delta_x;
        } else if t_max_y < t_max_z {
            block_y += step_y;
            t = t_max_y;
            t_max_y += t_delta_y;
        } else {
            block_z += step_z;
            t = t_max_z;
            t_max_z += t_delta_z;
        }
        if t > REACH { return None; }
        let block = blocks.get(world.get_block(block_x, block_y, block_z));
        if block.collidable {
            return Some(((block_x, block_y, block_z), prev));
        }
        prev = (block_x, block_y, block_z);
    }
}

pub fn frustum_planes(m: Mat4) -> [Vec4; 6] {
    let r0 = m.row(0);
    let r1 = m.row(1);
    let r2 = m.row(2);
    let r3 = m.row(3);
    [r3 + r0,
    r3 - r0,
    r3 + r1,
    r3 - r1,
    r2,
    r3- r2]
}

pub fn box_visible(planes: &[Vec4; 6], min: Vec3, max: Vec3) -> bool {
    for p in planes {
        let x = if p.x >= 0.0 { max.x } else { min.x };
        let y = if p.y >= 0.0 { max.y } else { min.y };
        let z = if p.z >= 0.0 { max.z } else { min.z };
        if p.x * x + p.y * y + p.z * z + p.w < 0.0 {
            return false;
        }
    }
    true
}