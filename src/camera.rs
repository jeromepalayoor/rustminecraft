use std::f32::consts::PI;
use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3};
use crate::input::Input;

const SENSITIVITY: f32 = 0.002;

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
        let look = Vec3::new(self.pitch.cos() * self.yaw.cos(), self.pitch.sin(), self.pitch.cos() * self.yaw.sin());
        let view = look_at_mat4(self.position, self.position + look, Vec3::Y);
        let projection = perspective(PI/4.0,  aspect, 0.1, 1000.0);
        projection * view
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.yaw += input.mouse_dx * SENSITIVITY;
        self.pitch = (self.pitch - input.mouse_dy * SENSITIVITY).clamp(-1.5, 1.5);
        let forward: Vec3 = Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin());
        let right: Vec3 = forward.cross(Vec3::Y);
        let up: Vec3 = Vec3::Y;
        let speed: f32 = 100.0 * dt;
        if input.forward {
            self.position += forward * speed;
        }
        if input.back {
            self.position -= forward * speed;
        }
        if input.right {
            self.position += right * speed;
        }
        if input.left {
            self.position -= right * speed;
        }
        if input.up {
            self.position += up * speed;
        }
        if input.down {
            self.position -= up * speed;
        }
    }
}