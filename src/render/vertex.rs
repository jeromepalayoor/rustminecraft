#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub a: u32,
    pub b: u32,
}

impl Vertex {
    pub fn new(x: u32, y: u32, z: u32, u: u32, v: u32, ao: u32, face: u32, tile: u32, light: u32, block: u32) -> Vertex {
        Vertex {
            a: x | z << 5 | y << 10 | u << 19 | v << 20 | ao << 21 | face << 23 | light << 26,
            b: tile | block << 8,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LineVertex {
    pub position: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct EntityVertex {
    pub position: [f32; 3],
    pub uv: [f32; 2],
    pub shade: f32,
}