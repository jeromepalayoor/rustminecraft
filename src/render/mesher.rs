use crate::{render::vertex::Vertex, world::{block::{BlockId, BlockInfo, Blocks, is_solid}, chunk::{Chunk, HEIGHT, WIDTH}, noise}};

const UV_DEFAULT: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
const UV_POS_Z: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
const UV_POS_X: [[f32; 2]; 4] = [[1.0, 1.0], [1.0, 0.0], [0.0, 1.0], [0.0, 0.0]];
const UV_NEG_X: [[f32; 2]; 4] = [[0.0, 1.0], [0.0, 0.0], [1.0, 1.0], [1.0, 0.0]];
const UV_NEG_Z: [[f32; 2]; 4] = [[1.0, 1.0], [0.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
const UV_TOP: [[[f32; 2]; 4]; 4] = [
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]], // 0°
    [[1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, 1.0]], // 90°
    [[1.0, 1.0], [0.0, 1.0], [1.0, 0.0], [0.0, 0.0]], // 180°
    [[0.0, 1.0], [0.0, 0.0], [1.0, 1.0], [1.0, 0.0]], // 270°
];
const AO: [f32; 4] = [0.4, 0.5, 0.6, 1.0];
const DEEP_MARGIN: i32 = 12;

#[derive(Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub water_v: Vec<Vertex>,
    pub water_i: Vec<u32>,
    pub deep_v: Vec<Vertex>,
    pub deep_i: Vec<u32>,
}

pub fn build_mesh(n: &[&Chunk; 9], blocks: &Blocks) -> MeshData {
    let chunk = n[4];
    let mut m = MeshData::default();
    let solid = |x: i32, y: i32, z: i32| is_solid(block_at(n, x, y, z), blocks);
    for x in 0..WIDTH {
        for z in 0..WIDTH {
            let xoff = chunk.cx * WIDTH as i32;
            let zoff = chunk.cz * WIDTH as i32;
            for y in 0..HEIGHT {
                let (fx, fy, fz) = ((x as i32 + xoff) as f32, y as f32, (z as i32 + zoff) as f32);
                let (wx, wy, wz) = (x as i32 + xoff, y as i32, z as i32 + zoff);
                let (lx, ly, lz) = (x as i32, y as i32, z as i32);
                let id: BlockId = chunk.get(lx, ly, lz);
                let info: &BlockInfo = blocks.get(id);
                if !info.solid {
                    continue;
                }
                let deep = !chunk.open[x][z] && ly < chunk.safe[x][z] as i32 - DEEP_MARGIN;
                let (vs, is) = if info.transparent {
                    (&mut m.water_v, &mut m.water_i)
                } else if deep {
                    (&mut m.deep_v, &mut m.deep_i)
                } else {
                    (&mut m.vertices, &mut m.indices)
                };
                if face_visible(id, chunk.get(lx, ly + 1, lz), blocks) {
                    let rot = (noise::hash(wx, wz, wy as u32) % 4) as usize;
                    let ao = face_ao(&solid, [lx, ly + 1, lz], [1, 0, 0], [0, 0, 1]);
                    add_face(vs, is, [
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_TOP[rot], info.top, ao, true);
                }
                if face_visible(id, chunk.get(lx, ly - 1, lz), blocks) {
                    let ao = face_ao(&solid, [lx, ly - 1, lz], [1, 0, 0], [0, 0, 1]).map(|a| a * 0.5);
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0]
                    ], UV_DEFAULT, info.bottom, ao, false);
                }
                if face_visible(id, block_at(n, lx + 1, ly, lz), blocks) {
                    let ao = face_ao(&solid, [lx + 1, ly, lz], [0, 1, 0], [0, 0, 1]).map(|a| a * 0.6);
                    add_face(vs, is, [
                        [fx + 1.0, fy, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_POS_X, info.side, ao, false);
                }
                if face_visible(id, block_at(n, lx - 1, ly, lz), blocks) {
                    let ao = face_ao(&solid, [lx - 1, ly, lz], [0, 1, 0], [0, 0, 1]).map(|a| a * 0.6);
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0]
                    ], UV_NEG_X, info.side, ao, true);
                }
                if face_visible(id, block_at(n, lx, ly, lz + 1), blocks) {
                    let ao = face_ao(&solid, [lx, ly, lz + 1], [1, 0, 0], [0, 1, 0]).map(|a| a * 0.8);
                    add_face(vs, is, [
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_POS_Z, info.side, ao, false);
                }
                if face_visible(id, block_at(n, lx, ly, lz - 1), blocks) {
                    let ao = face_ao(&solid, [lx, ly, lz - 1], [1, 0, 0], [0, 1, 0]).map(|a| a * 0.8);
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz]
                    ], UV_NEG_Z, info.side, ao, true);
                }
            }
        }
    }
    m
}

fn add_face(vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>, corners: [[f32; 3]; 4], local: [[f32; 2]; 4], uv: [f32; 4], shade: [f32; 4], flip: bool) {
    let base = vertices.len() as u32;
    for i in 0..4 {
        let u = uv[0] + local[i][0] * (uv[2] - uv[0]);
        let v = uv[1] + local[i][1] * (uv[3] - uv[1]);
        vertices.push(Vertex { position: corners[i], colour: [shade[i]; 3], uv: [u, v] });
    }
    let diag_03 = shade[0] + shade[3] < shade[1] + shade[2];
    let idx: [u32; 6] = match (flip, diag_03) {
        (false, false) => [0, 1, 2, 2, 1, 3],
        (true,  false) => [2, 1, 0, 3, 1, 2],
        (false, true)  => [0, 1, 3, 0, 3, 2],
        (true,  true)  => [3, 1, 0, 2, 3, 0],
    };
    for k in idx {
        indices.push(base + k);
    }
}

fn face_visible(cur: BlockId, neighbour: BlockId, blocks: &Blocks) -> bool {
    neighbour != cur && blocks.get(neighbour).transparent
}

fn block_at(n: &[&Chunk; 9], x: i32, y: i32, z: i32) -> BlockId {
    let w = WIDTH as i32;
    let dx = x.div_euclid(w);
    let dz = z.div_euclid(w);
    n[((dz + 1) * 3 + (dx + 1)) as usize].get(x.rem_euclid(w), y, z.rem_euclid(w))
}

fn ao_level(side1: bool, side2: bool, corner: bool) -> usize {
    if side1 && side2 {
        return 0
    }
    3 - (side1 as usize + side2 as usize + corner as usize)
}

fn face_ao(solid: &impl Fn(i32, i32, i32) -> bool, p: [i32; 3], u: [i32; 3], v: [i32; 3]) -> [f32; 4] {
    let mut ao = [0.0f32; 4];
    for i in 0..4 {
        let du = if i % 2 == 0 { -1 } else { 1 };
        let dv = if i < 2 { -1 } else { 1 };
        let s1 = solid(p[0] + du * u[0], p[1] + du * u[1], p[2] + du * u[2]);
        let s2 = solid(p[0] + dv * v[0], p[1] + dv * v[1], p[2] + dv * v[2]);
        let c = solid(
            p[0] + du * u[0] + dv * v[0],
            p[1] + du * u[1] + dv * v[1],
            p[2] + du * u[2] + dv * v[2],
        );
        ao[i] = AO[ao_level(s1, s2, c)];
    }
    ao
}