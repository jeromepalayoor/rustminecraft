use std::f32::consts::PI;
use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3};
use crate::input::Input;

const SENSITIVITY: f32 = 0.002;
const EYE_HEIGHT: f32 = 1.9;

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

    pub fn update(&mut self,input: &mut &Input, position: Vec3) {
        self.yaw += input.mouse_dx * SENSITIVITY;
        self.pitch = (self.pitch - input.mouse_dy * SENSITIVITY).clamp(-1.5, 1.5);
        self.position = position + Vec3::Y * EYE_HEIGHT;
    }
}