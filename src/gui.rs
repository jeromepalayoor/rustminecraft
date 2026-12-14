pub const SCALE: f32 = 3.0;
const WHITE_PX: (f32, f32) = (1.0, 0.0);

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

pub fn px_to_uv(px: f32, py: f32) -> [f32; 2] {
    return [px / 256.0, py / 256.0];
}

pub fn to_clip(px: f32, py: f32, w: f32, h: f32) -> [f32; 2] {
    let cx: f32 = px / w * 2.0 - 1.0;
    let cy: f32 = (h - py) / h * 2.0 - 1.0;
    [cx, cy]
}

pub fn rect(x: f32, y: f32, w: f32, h: f32, colour: [f32; 4], screen_w: f32, screen_h: f32, uv: [f32; 2]) -> Vec<GuiVertex> {
    sprite(x, y, w, h, uv, uv, colour, screen_w, screen_h)
}

pub fn quad(tl: [f32; 2], tr: [f32; 2], bl: [f32; 2], br: [f32; 2], uv_min: [f32; 2], uv_max: [f32; 2], colour: [f32; 4], screen_w: f32, screen_h: f32) -> Vec<GuiVertex> {
    let tl: [f32; 2] = to_clip(tl[0], tl[1], screen_w, screen_h);
    let tr: [f32; 2] = to_clip(tr[0], tr[1], screen_w, screen_h);
    let bl: [f32; 2] = to_clip(bl[0], bl[1], screen_w, screen_h);
    let br: [f32; 2] = to_clip(br[0], br[1], screen_w, screen_h);
    let mut vertices: Vec<GuiVertex> = Vec::new();
    vertices.push(GuiVertex::new(tl, colour, uv_min));
    vertices.push(GuiVertex::new(bl, colour, [uv_min[0], uv_max[1]]));
    vertices.push(GuiVertex::new(tr, colour, [uv_max[0], uv_min[1]]));
    vertices.push(GuiVertex::new(tr, colour, [uv_max[0], uv_min[1]]));
    vertices.push(GuiVertex::new(bl, colour, [uv_min[0], uv_max[1]]));
    vertices.push(GuiVertex::new(br, colour, uv_max));
    vertices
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

pub fn iso_cube(x: f32, y: f32, s: f32, top: [f32; 4], side: [f32; 4], screen_w: f32, screen_h: f32) -> Vec<GuiVertex> {
    let l = s / 1.732;
    let a: [f32; 2] = [x + s / 2.0, y];
    let b: [f32; 2] = [x + s, y + l / 2.0];
    let c: [f32; 2] = [x, y + l / 2.0];
    let d: [f32; 2] = [x + s / 2.0, y + l];
    let e: [f32; 2] = [x, y + l * 1.5];
    let f: [f32; 2] = [x + s / 2.0, y + l * 2.0];
    let g: [f32; 2] = [x + s, y + l * 1.5];
    let mut vertices: Vec<GuiVertex> = Vec::new();
    let t_min: [f32; 2] = [top[0], top[1]];
    let t_max: [f32; 2] = [top[2], top[3]];
    let s_min: [f32; 2] = [side[0], side[1]];
    let s_max: [f32; 2] = [side[2], side[3]];
    vertices.extend(quad(a, b, c, d, t_min, t_max, [1.0, 1.0, 1.0, 1.0], screen_w, screen_h));
    vertices.extend(quad(c, d, e, f, s_min, s_max, [0.6, 0.6, 0.6, 1.0], screen_w, screen_h));
    vertices.extend(quad(d,b, f, g, s_min, s_max, [0.8, 0.8, 0.8, 1.0], screen_w, screen_h));
    vertices
}

pub fn text(x: f32, y: f32, txt: &str, screen_w: f32, screen_h: f32, colour: [f32; 4], scale: f32) -> Vec<GuiVertex> {
    let mut vertices: Vec<GuiVertex> = Vec::new();
    let mut curr_x = 0.0;
    for b in txt.bytes() {
        let tl = [x + curr_x, y];
        let tr = [x + curr_x +  6.0 * scale, y];
        let bl = [x + curr_x, y + 8.0 * scale];
        let br = [x + curr_x +  6.0 * scale, y + 8.0 * scale];
        match b {
            b'A'..=b'Z' => {
                let index = (b - b'A') as f32;
                vertices.extend(quad(tl, tr, bl, br, px_to_uv(index * 6.0, 0.0), px_to_uv(index * 6.0 + 6.0, 8.0), colour, screen_w, screen_h));
                curr_x += 6.0 * scale;
            }
            b'a'..=b'z' => {
                let index = (b - b'a') as f32;
                vertices.extend(quad(tl, tr, bl, br, px_to_uv(index * 6.0, 8.0), px_to_uv(index * 6.0 + 6.0, 16.0), colour, screen_w, screen_h));
                curr_x += 6.0 * scale;
            }
            b'0'..=b'9' => {
                let index = (b - b'0') as f32;
                vertices.extend(quad(tl, tr, bl, br, px_to_uv(index * 6.0, 16.0), px_to_uv(index * 6.0 + 6.0, 24.0), colour, screen_w, screen_h));
                curr_x += 6.0 * scale;
            }
            b' ' => {
                vertices.extend(quad(tl, tr, bl, br, px_to_uv(27.0 * 6.0, 0.0), px_to_uv(27.0 * 6.0 + 6.0, 8.0), colour, screen_w, screen_h));
                curr_x += 6.0 * scale;
            }
            b'-' | b'.' => {
                let (w, top) = if b == b'-' { (3.0, 3.0) } else { (1.0, 7.0) };
                let uv = px_to_uv(WHITE_PX.0 + 0.5, WHITE_PX.1 + 0.5);
                let l = x + curr_x;
                let t = y + top * scale;
                let r = l + w * scale;
                let bt = t + scale;
                vertices.extend(quad([l, t], [r, t], [l, bt], [r, bt], uv, uv, colour, screen_w, screen_h));
                curr_x += (w + 1.0) * scale;
            }
            b':' => {
                let uv = px_to_uv(WHITE_PX.0 + 0.5, WHITE_PX.1 + 0.5);
                let l = x + curr_x;
                let r = l + scale;
                for row in [2.0, 6.0] {
                    let t = y + row * scale;
                    let bt = t + scale;
                    vertices.extend(quad([l, t], [r, t], [l, bt], [r, bt], uv, uv, colour, screen_w, screen_h));
                }
                curr_x += 2.0 * scale;
            }
            _ => {}
        }
    }
    let mut out = rect(x - 3.0 * scale, y - 3.0 * scale, curr_x + 6.0 * scale, 14.0 * scale, [0.0, 0.0, 0.0, 0.5], screen_w, screen_h, px_to_uv(WHITE_PX.0 + 0.5, WHITE_PX.1 + 0.5));
    out.extend(vertices);
    out
}