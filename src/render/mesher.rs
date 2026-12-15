use crate::{world::block::{BlockId, BlockInfo, Blocks}, world::chunk::{Chunk, HEIGHT, WIDTH}, world::noise, render::vertex::Vertex};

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

pub fn build_mesh(chunk: &Chunk, pos_x: &Chunk, neg_x: &Chunk, pos_z: &Chunk, neg_z: &Chunk, blocks: &Blocks) -> (Vec<Vertex>, Vec<u32>, Vec<Vertex>, Vec<u32>) {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut water_vertices: Vec<Vertex> = Vec::new();
    let mut water_indices: Vec<u32> = Vec::new();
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
                let (vs, is) = if info.transparent { (&mut water_vertices, &mut water_indices) } else { (&mut vertices, &mut indices) };
                if face_visible(id, chunk.get(lx, ly + 1, lz), blocks) {
                    let rot = (noise::hash(wx, wz, wy as u32) % 4) as usize;
                    add_face(vs, is,   [
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_TOP[rot], info.top, 1.0 , true);
                }
                if face_visible(id, chunk.get(lx, ly - 1, lz), blocks) {
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0]
                    ], UV_DEFAULT, info.bottom, 0.5, false);
                }
                if face_visible(id, if x == WIDTH - 1 {pos_x.get(0, ly, lz)} else {chunk.get(lx + 1, ly, lz)}, blocks) {
                    add_face(vs, is, [
                        [fx + 1.0, fy, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_POS_X, info.side, 0.6, false);
                }
                if face_visible(id, if x == 0 {neg_x.get(WIDTH as i32 - 1, ly, lz)} else {chunk.get(lx - 1, ly, lz)}, blocks)  {
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0]
                    ], UV_NEG_X, info.side, 0.6, true);
                }
                if face_visible(id, if z == WIDTH - 1 {pos_z.get(lx, ly, 0)} else {chunk.get(lx, ly, lz + 1)}, blocks)  {
                    add_face(vs, is, [
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], UV_POS_Z, info.side, 0.8, false);
                }
                if face_visible(id, if z == 0 {neg_z.get(lx, ly, WIDTH as i32 - 1)} else {chunk.get(lx, ly, lz - 1)}, blocks)  {
                    add_face(vs, is, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz]
                    ], UV_NEG_Z, info.side,  0.8, true);
                }
            }
        }
    }
    (vertices, indices, water_vertices, water_indices)
}

fn add_face(vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>, corners: [[f32; 3]; 4], local: [[f32; 2]; 4], uv: [f32; 4], shade: f32, flip: bool) {
    let base = vertices.len() as u32;
    for i in 0..4 {
        let u = uv[0] + local[i][0] * (uv[2] - uv[0]);
        let v = uv[1] + local[i][1] * (uv[3] - uv[1]);
        vertices.push(Vertex { position: corners[i], colour: [shade, shade, shade], uv: [u, v] });
    }
    if flip {
        indices.push(base + 2);
        indices.push(base + 1);
        indices.push(base);
        indices.push(base + 3);
        indices.push(base + 1);
        indices.push(base + 2);
    } else {
        indices.push(base);
        indices.push(base + 1);
        indices.push(base + 2);
        indices.push(base + 2);
        indices.push(base + 1);
        indices.push(base + 3);
    }
}

fn face_visible(cur: BlockId, neighbour: BlockId, blocks: &Blocks) -> bool {
    neighbour != cur && blocks.get(neighbour).transparent
}