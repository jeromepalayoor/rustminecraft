use std::collections::VecDeque;

use crate::{
    render::{culling::{self, SECTION, SECTIONS, SectionPockets}, vertex::Vertex}, world::{block::{BlockId, Blocks, is_solid}, chunk::{Chunk, HEIGHT, WIDTH}, noise},
};

const UV_DEFAULT: [[u32; 2]; 4] = [[0, 0], [1, 0], [0, 1], [1, 1]];
const UV_POS_Z: [[u32; 2]; 4] = [[0, 1], [1, 1], [0, 0], [1, 0]];
const UV_POS_X: [[u32; 2]; 4] = [[1, 1], [1, 0], [0, 1], [0, 0]];
const UV_NEG_X: [[u32; 2]; 4] = [[0, 1], [0, 0], [1, 1], [1, 0]];
const UV_NEG_Z: [[u32; 2]; 4] = [[1, 1], [0, 1], [1, 0], [0, 0]];
const UV_TOP: [[[u32; 2]; 4]; 4] = [
    [[0, 0], [1, 0], [0, 1], [1, 1]], // 0°
    [[1, 0], [1, 1], [0, 0], [0, 1]], // 90°
    [[1, 1], [0, 1], [1, 0], [0, 0]], // 180°
    [[0, 1], [0, 0], [1, 1], [1, 0]], // 270°
];
const AO: [f32; 4] = [0.4, 0.5, 0.6, 1.0];

const NEG_X: u32 = 0;
const POS_X: u32 = 1;
const NEG_Y: u32 = 2;
const POS_Y: u32 = 3;
const NEG_Z: u32 = 4;
const POS_Z: u32 = 5;

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub sections: [u32; SECTIONS + 1],
    pub water: Vec<Vertex>,
    pub pockets: [SectionPockets; SECTIONS],
    pub top: usize,
}

pub fn build_mesh(n: &[&Chunk; 9], blocks: &Blocks) -> MeshData {
    let chunk = n[4];
    let mut m = MeshData {
        vertices: Vec::new(),
        sections: [0; SECTIONS + 1],
        water: Vec::new(),
        pockets: std::array::from_fn(|_| Vec::new()),
        top: 0,
    };
    let solid = |x: i32, y: i32, z: i32| is_solid(block_at(n, x, y, z), blocks);
    let mut sky = [[-1i32; 48]; 48];
    for x in -16..=31 {
        for z in -16..=31 {
            for y in (0..HEIGHT as i32).rev() {
                if solid(x, y, z) {
                    sky[(x + 16) as usize][(z + 16) as usize] = y;
                    break;
                }
            }
        }
    }
    let mut light = vec![0u8; 48 * 48 * HEIGHT];
    let mut queue: VecDeque<(i32, i32, i32)> = VecDeque::new();
    for x in -16..=31 {
        for z in -16..=31 {
            let top = sky[(x + 16) as usize][(z + 16) as usize];
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if nx < -16 || nx > 31 || nz < -16 || nz > 31 {
                    continue;
                }
                let neighbour_top = sky[(nx + 16) as usize][(nz + 16) as usize];
                for y in top + 1..=neighbour_top {
                    queue.push_back((x, y, z));
                }
            }
        }
    }
    spread(&mut light, &mut queue, |l, x, y, z| light_at(l, &sky, x, y, z), &solid);
    let mut queue: VecDeque<(i32, i32, i32)> = VecDeque::new();
    let mut block_light = vec![0u8; 48 * 48 * HEIGHT];
    for x in -16..=31 {
        for z in -16..=31 {
            for y in 0..HEIGHT as i32 {
                let id = block_at(n, x, y, z);
                let emit = blocks.get(id).emit;
                if emit > 0 {
                    block_light[idx(x, y, z)] = emit;
                    queue.push_back((x, y, z));
                }
            }
        }
    }
    spread(&mut block_light, &mut queue, |l, x, y, z| l[idx(x, y, z)], &solid);
    let xoff = chunk.cx * WIDTH as i32;
    let zoff = chunk.cz * WIDTH as i32;
    for s in 0..SECTIONS {
        m.sections[s] = (m.vertices.len() / 4) as u32;
        for y in s * SECTION..(s + 1) * SECTION {
            for z in 0..WIDTH {
                for x in 0..WIDTH {
                    let (lx, ly, lz) = (x as i32, y as i32, z as i32);
                    let id: BlockId = chunk.get(lx, ly, lz);
                    let info = blocks.get(id);
                    if !info.solid {
                        continue;
                    }
                    m.top = s;
                    let out = if info.transparent { &mut m.water } else { &mut m.vertices };
                    let (x, y, z) = (x as u32, y as u32, z as u32);
                    if face_visible(id, chunk.get(lx, ly + 1, lz), blocks) {
                        let mut rot: usize = 0;
                        if info.random_top {
                            rot = (noise::hash(lx + xoff, lz + zoff, y) % 4) as usize;
                        }
                        let ao = face_ao(&solid, [lx, ly + 1, lz], [1, 0, 0], [0, 0, 1]);
                        add_face(out, [[x, y + 1, z], [x + 1, y + 1, z], [x, y + 1, z + 1], [x + 1, y + 1, z + 1]],
                            UV_TOP[rot], tile(info.top), ao, POS_Y, true,
                            light_at(&light, &sky, lx, ly + 1, lz) as u32, block_light_at(&block_light, lx, ly + 1, lz) as u32);
                    }
                    if face_visible(id, chunk.get(lx, ly - 1, lz), blocks) {
                        let ao = face_ao(&solid, [lx, ly - 1, lz], [1, 0, 0], [0, 0, 1]);
                        add_face(out, [[x, y, z], [x + 1, y, z], [x, y, z + 1], [x + 1, y, z + 1]],
                            UV_DEFAULT, tile(info.bottom), ao, NEG_Y, false,
                            light_at(&light, &sky, lx, ly - 1, lz) as u32, block_light_at(&block_light, lx, ly - 1, lz) as u32);
                    }
                    if face_visible(id, block_at(n, lx + 1, ly, lz), blocks) {
                        let ao = face_ao(&solid, [lx + 1, ly, lz], [0, 1, 0], [0, 0, 1]);
                        add_face(out, [[x + 1, y, z], [x + 1, y + 1, z], [x + 1, y, z + 1], [x + 1, y + 1, z + 1]],
                            UV_POS_X, tile(info.side), ao, POS_X, false,
                            light_at(&light, &sky, lx + 1, ly, lz) as u32, block_light_at(&block_light, lx + 1, ly, lz) as u32);
                    }
                    if face_visible(id, block_at(n, lx - 1, ly, lz), blocks) {
                        let ao = face_ao(&solid, [lx - 1, ly, lz], [0, 1, 0], [0, 0, 1]);
                        add_face(out, [[x, y, z], [x, y + 1, z], [x, y, z + 1], [x, y + 1, z + 1]],
                            UV_NEG_X, tile(info.side), ao, NEG_X, true,
                            light_at(&light, &sky, lx - 1, ly, lz) as u32, block_light_at(&block_light, lx - 1, ly, lz) as u32);
                    }
                    if face_visible(id, block_at(n, lx, ly, lz + 1), blocks) {
                        let ao = face_ao(&solid, [lx, ly, lz + 1], [1, 0, 0], [0, 1, 0]);
                        add_face(out, [[x, y, z + 1], [x + 1, y, z + 1], [x, y + 1, z + 1], [x + 1, y + 1, z + 1]],
                            UV_POS_Z, tile(info.side), ao, POS_Z, false,
                            light_at(&light, &sky, lx, ly, lz + 1) as u32, block_light_at(&block_light, lx, ly, lz + 1) as u32);
                    }
                    if face_visible(id, block_at(n, lx, ly, lz - 1), blocks) {
                        let ao = face_ao(&solid, [lx, ly, lz - 1], [1, 0, 0], [0, 1, 0]);
                        add_face(out, [[x, y, z], [x + 1, y, z], [x, y + 1, z], [x + 1, y + 1, z]],
                            UV_NEG_Z, tile(info.side), ao, NEG_Z, true,
                            light_at(&light, &sky, lx, ly, lz - 1) as u32, block_light_at(&block_light, lx, ly, lz - 1) as u32);
                    }
                }
            }
        }
        m.pockets[s] = culling::section_pockets(chunk, s, blocks);
    }
    m.sections[SECTIONS] = (m.vertices.len() / 4) as u32;
    m
}

fn tile(uv: [f32; 4]) -> u32 {
    let tx = (uv[0] * 16.0).round() as u32;
    let ty = (uv[1] * 16.0).round() as u32;
    ty * 16 + tx
}

fn add_face(out: &mut Vec<Vertex>, corners: [[u32; 3]; 4], uv: [[u32; 2]; 4], tile: u32, ao: [usize; 4], face: u32, flip: bool, light: u32, block: u32) {
    let shade = ao.map(|a| AO[a]);
    let diag_03 = shade[0] + shade[3] < shade[1] + shade[2];
    let order: [usize; 4] = match (flip, diag_03) {
        (false, false) => [0, 1, 2, 3],
        (true, false) => [3, 1, 2, 0],
        (false, true) => [2, 0, 3, 1],
        (true, true) => [1, 0, 3, 2],
    };
    for i in order {
        let [x, y, z] = corners[i];
        out.push(Vertex::new(x, y, z, uv[i][0], uv[i][1], ao[i] as u32, face, tile, light, block));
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

fn face_ao(solid: &impl Fn(i32, i32, i32) -> bool, p: [i32; 3], u: [i32; 3], v: [i32; 3]) -> [usize; 4] {
    let mut ao = [0; 4];
    for (i, a) in ao.iter_mut().enumerate() {
        let du = if i % 2 == 0 { -1 } else { 1 };
        let dv = if i < 2 { -1 } else { 1 };
        let s1 = solid(p[0] + du * u[0], p[1] + du * u[1], p[2] + du * u[2]);
        let s2 = solid(p[0] + dv * v[0], p[1] + dv * v[1], p[2] + dv * v[2]);
        let c = solid(
            p[0] + du * u[0] + dv * v[0],
            p[1] + du * u[1] + dv * v[1],
            p[2] + du * u[2] + dv * v[2],
        );
        *a = ao_level(s1, s2, c);
    }
    ao
}

fn idx(x: i32, y: i32, z: i32) -> usize {
    (x + 16) as usize + (z + 16) as usize * 48 + y as usize * 48 * 48
}

fn light_at(light: &[u8], sky: &[[i32; 48]; 48], x: i32, y: i32, z: i32) -> u8 {
    if y < 0 {
        return 0;
    }
    if y > sky[(x + 16) as usize][(z + 16) as usize] {
        15
    } else {
        light[idx(x, y, z)]
    }
}

fn block_light_at(block_light: &[u8], x: i32, y: i32, z: i32) -> u8 {
    if y < 0 || y >= HEIGHT as i32 { 0 } else { block_light[idx(x, y, z)] }
}

fn spread(light: &mut [u8], queue: &mut VecDeque<(i32, i32, i32)>, level_at: impl Fn(&[u8], i32, i32, i32) -> u8, solid: &impl Fn(i32, i32, i32) -> bool) {
    while let Some((x, y, z)) = queue.pop_front() {
        let level = level_at(light, x, y, z);
        if level <= 1 {
            continue;
        }
        for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
            let (nx, ny, nz) = (x + dx, y + dy, z + dz);
            if nx < -16 || nx > 31 || nz < -16 || nz > 31 || ny < 0 || ny >= HEIGHT as i32 {
                continue;
            }
            if solid(nx, ny, nz) {
                continue;
            }
            if level_at(light, nx, ny, nz) < level - 1 {
                light[idx(nx, ny, nz)] = level - 1;
                queue.push_back((nx, ny, nz));
            }
        }
    }
}