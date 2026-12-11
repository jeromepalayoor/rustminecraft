pub const SCALE: f32 = 3.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GuiVertex {
    pub position: [f32; 2],
    pub colour: [f32; 4],
    pub uv: [f32; 2],
}

impl GuiVertex {
    pub fn new(position: [f32; 2], colour: [f32; 4], uv: [f32; 2]) -> GuiVertex {
        Self { position, colour, uv}
    }
}

pub fn to_clip(px: f32, py: f32, w: f32, h: f32) -> [f32; 2] {
    let cx: f32 = px / w * 2.0 - 1.0;
    let cy: f32 = (h - py) / h * 2.0 - 1.0;
    [cx, cy]
}

pub fn _rect(x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], screen_w: f32, screen_h: f32, uv: [f32; 2]) -> Vec<GuiVertex> {
    sprite(x, y, w, h, uv, uv, colour, screen_w, screen_h)
}

pub fn sprite(x: f32, y: f32, w: f32, h: f32, uv_min: [f32; 2], uv_max: [f32; 2], colour: [f32; 4], screen_w: f32, screen_h: f32) -> Vec<GuiVertex> {
    let v0pos: [f32; 2] = to_clip(x, y, screen_w, screen_h);
    let v1pos: [f32; 2] = to_clip(x, y + h, screen_w, screen_h);
    let v2pos: [f32; 2] = to_clip(x + w, y, screen_w, screen_h);
    let v3pos: [f32; 2] = to_clip(x + w, y + h, screen_w, screen_h);
    let mut vertices: Vec<GuiVertex> = Vec::new();
    vertices.push(GuiVertex::new(v0pos, colour, uv_min));
    vertices.push(GuiVertex::new(v1pos, colour, [uv_min[0], uv_max[1]]));
    vertices.push(GuiVertex::new(v2pos, colour, [uv_max[0], uv_min[1]]));
    vertices.push(GuiVertex::new(v2pos, colour, [uv_max[0], uv_min[1]]));
    vertices.push(GuiVertex::new(v1pos, colour, [uv_min[0], uv_max[1]]));
    vertices.push(GuiVertex::new(v3pos, colour, uv_max));
    vertices
}

pub fn px_to_uv(px: f32, py: f32) -> [f32; 2] {
    return [px / 256.0, py / 256.0];
}