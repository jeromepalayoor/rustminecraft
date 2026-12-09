use std::f32::consts::PI;

use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Vec3};

pub fn camera_matrix(aspect: f32) -> Mat4 {
    let view: Mat4 = look_at_mat4(Vec3::new(-2.0, 1.5, -2.0), Vec3::ZERO, Vec3::Y);
    let projection = perspective(PI/4.0,  aspect, 0.1, 100.0);
    projection * view
}