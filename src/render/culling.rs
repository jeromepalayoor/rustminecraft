use glam::{Mat4, Vec3, Vec4};

use crate::render::camera::box_visible;
use crate::world::World;
use crate::world::block::{Blocks, is_solid};
use crate::world::chunk::{Chunk, HEIGHT, WIDTH};

pub type FaceMask = [u64; 4];
pub type SectionPockets = Vec<Pocket>;

const FULL: FaceMask = [u64::MAX; 4];
const EMPTY: FaceMask = [0; 4];
const DIRS: [(i32, i32, i32); 6] = [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)];
const NO_RECT: [u8; 4] = [16, 16, 0, 0];
const FULL_POCKET: Pocket = Pocket { faces: [FULL; 6], rects: [[0, 0, 15, 15]; 6] };
pub const SECTION: usize = 16;
pub const SECTIONS: usize = HEIGHT / SECTION;

#[derive(Clone)]
pub struct Pocket {
    pub faces: [FaceMask; 6],
    pub rects: [[u8; 4]; 6],
}

fn cell_bit(face: usize, x: usize, y: usize, z: usize) -> usize {
    match face / 2 {
        0 => z + 16 * y,
        1 => x + 16 * z,
        _ => x + 16 * y,
    }
}

fn grow(r: &mut [u8; 4], bit: usize) {
    let (u, v) = ((bit % 16) as u8, (bit / 16) as u8);
    *r = [r[0].min(u), r[1].min(v), r[2].max(u), r[3].max(v)];
}

fn union(a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

fn touches(a: &FaceMask, b: &FaceMask) -> bool {
    (a[0] & b[0]) | (a[1] & b[1]) | (a[2] & b[2]) | (a[3] & b[3]) != 0
}

fn or(a: &mut FaceMask, b: &FaceMask) {
    for k in 0..4 {
        a[k] |= b[k];
    }
}

fn flood(open: &mut [bool; 4096], seed: Option<usize>) -> Vec<Pocket> {
    const N: usize = SECTION;
    let mut pockets = Vec::new();
    let mut stack: Vec<u16> = Vec::with_capacity(1024);
    let starts: Box<dyn Iterator<Item = usize>> = match seed {
        Some(i) => Box::new(std::iter::once(i)),
        None => Box::new(0..N * N * N),
    };
    for start in starts {
        if !open[start] {
            continue;
        }
        open[start] = false;
        stack.push(start as u16);
        let mut p = Pocket { faces: [EMPTY; 6], rects: [NO_RECT; 6] };
        let mut touched = false;
        while let Some(i) = stack.pop() {
            let i = i as usize;
            let (x, z, y) = (i % N, (i / N) % N, i / (N * N));
            let edges = [x == 0, x == N - 1, y == 0, y == N - 1, z == 0, z == N - 1];
            for (f, &on) in edges.iter().enumerate() {
                if on {
                    let b = cell_bit(f, x, y, z);
                    p.faces[f][b / 64] |= 1 << (b % 64);
                    grow(&mut p.rects[f], b);
                    touched = true;
                }
            }
            let mut visit = |j: usize| {
                if open[j] {
                    open[j] = false;
                    stack.push(j as u16);
                }
            };
            if x > 0 { visit(i - 1) }
            if x < N - 1 { visit(i + 1) }
            if z > 0 { visit(i - N) }
            if z < N - 1 { visit(i + N) }
            if y > 0 { visit(i - N * N) }
            if y < N - 1 { visit(i + N * N) }
        }
        if touched {
            pockets.push(p);
        }
    }
    pockets
}

pub fn section_pockets(chunk: &Chunk, s: usize, blocks: &Blocks) -> SectionPockets {
    let mut open = [false; 4096];
    let mut count = 0;
    for (i, o) in open.iter_mut().enumerate() {
        let (x, z, y) = (i % SECTION, (i / SECTION) % SECTION, i / (SECTION * SECTION));
        *o = !is_solid(chunk.get(x as i32, (s * SECTION + y) as i32, z as i32), blocks);
        count += *o as usize;
    }
    match count {
        0 => Vec::new(),
        4096 => vec![FULL_POCKET],
        _ => flood(&mut open, None),
    }
}

pub fn camera_pocket(world: &World, blocks: &Blocks, camera: Vec3) -> [FaceMask; 6] {
    let (bx, by, bz) = (camera.x.floor() as i32, camera.y.floor() as i32, camera.z.floor() as i32);
    let w = WIDTH as i32;
    let Some(chunk) = world.get_chunk(bx.div_euclid(w), bz.div_euclid(w)) else { return [FULL; 6] };
    if by < 0 || by >= HEIGHT as i32 {
        return [FULL; 6];
    }
    let s = by as usize / SECTION;
    let mut open = [false; 4096];
    for (i, o) in open.iter_mut().enumerate() {
        let (x, z, y) = (i % SECTION, (i / SECTION) % SECTION, i / (SECTION * SECTION));
        *o = !is_solid(chunk.get(x as i32, (s * SECTION + y) as i32, z as i32), blocks);
    }
    let cell = bx.rem_euclid(w) as usize + bz.rem_euclid(w) as usize * SECTION + (by as usize % SECTION) * SECTION * SECTION;
    if !open[cell] {
        return [FULL; 6];
    }
    flood(&mut open, Some(cell)).first().map_or([EMPTY; 6], |p| p.faces)
}

pub fn camera_chunk(camera: Vec3) -> (i32, i32) {
    let w = WIDTH as f32;
    ((camera.x / w).floor() as i32, (camera.z / w).floor() as i32)
}

struct Node {
    faces: [FaceMask; 6],
    rect: [f32; 4],
}

pub struct Culler {
    radius: i32,
    width: usize,
    node_of: Vec<u32>,
    nodes: Vec<Node>,
    buckets: Vec<Vec<u32>>,
    pub visible: Vec<u32>,
}

impl Culler {
    pub fn new(radius: i32) -> Culler {
        let width = (2 * radius + 1) as usize;
        let buckets = (0..(2 * radius as usize + SECTIONS + 4)).map(|_| Vec::new()).collect();
        Culler { radius, width, node_of: Vec::new(), nodes: Vec::new(), buckets, visible: Vec::new() }
    }

    pub fn radius(&self) -> i32 {
        self.radius
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn cull(&mut self, camera: Vec3, view_proj: Mat4, planes: &[Vec4; 6], start: &[FaceMask; 6],
                chunks: &[Option<(&[SectionPockets; SECTIONS], usize)>]) {
        let r = self.radius;
        let w = self.width as i32;
        let layer = self.width * self.width;
        let (ccx, ccz) = camera_chunk(camera);
        let cy = ((camera.y / SECTION as f32).floor() as i32).clamp(-1, SECTIONS as i32);
        let mut ceiling = 0;
        for (slot, c) in chunks.iter().enumerate() {
            let (dx, dz) = (slot as i32 % w - r, slot as i32 / w - r);
            if dx * dx + dz * dz <= r * r {
                ceiling = ceiling.max(c.map_or(SECTIONS as i32 - 1, |c| c.1 as i32));
            }
        }

        self.node_of.clear();
        self.node_of.resize(layer * SECTIONS, 0);
        self.nodes.clear();
        self.visible.clear();
        for b in &mut self.buckets {
            b.clear();
        }

        let index = |dx: i32, sy: i32, dz: i32| sy as usize * layer + ((dz + r) * w + (dx + r)) as usize;
        let corner = |dx: i32, sy: i32, dz: i32| Vec3::new(((ccx + dx) * WIDTH as i32) as f32, (sy * SECTION as i32) as f32, ((ccz + dz) * WIDTH as i32) as f32);
        let in_view = |dx: i32, sy: i32, dz: i32| {
            let min = corner(dx, sy, dz);
            box_visible(&planes[..4], min, min + Vec3::splat(SECTION as f32))
        };
        const SCREEN: [f32; 4] = [-1.0, -1.0, 1.0, 1.0];

        let start_index = if (0..=ceiling).contains(&cy) {
            let s = index(0, cy, 0);
            self.nodes.push(Node { faces: [EMPTY; 6], rect: SCREEN });
            self.node_of[s] = 1;
            self.buckets[0].push(s as u32);
            Some(s)
        } else {
            let (sy, face) = if cy < 0 { (0, 2) } else { (ceiling, 3) };
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dz * dz <= r * r && in_view(dx, sy, dz) {
                        let s = index(dx, sy, dz);
                        let mut faces = [EMPTY; 6];
                        faces[face] = FULL;
                        self.nodes.push(Node { faces, rect: SCREEN });
                        self.node_of[s] = self.nodes.len() as u32;
                        self.buckets[(dx.abs() + dz.abs()) as usize].push(s as u32);
                    }
                }
            }
            None
        };

        let mut d = 0;
        while d < self.buckets.len() {
            let bucket = std::mem::take(&mut self.buckets[d]);
            for &s in &bucket {
                self.visible.push(s);
                let s = s as usize;
                let sy = (s / layer) as i32;
                let slot = s % layer;
                let dz = slot as i32 / w - r;
                let dx = slot as i32 % w - r;
                let node = &self.nodes[self.node_of[s] as usize - 1];
                let rect = node.rect;

                let mut exits = [EMPTY; 6];
                let mut exit_rects = [NO_RECT; 6];
                if Some(s) == start_index {
                    exits = *start;
                    for f in 0..6 {
                        for b in 0..256 {
                            if exits[f][b / 64] >> (b % 64) & 1 != 0 {
                                grow(&mut exit_rects[f], b);
                            }
                        }
                    }
                } else {
                    match chunks[slot] {
                        None => {
                            exits = [FULL; 6];
                            exit_rects = [[0, 0, 15, 15]; 6];
                        }
                        Some((sections, _)) => {
                            for p in &sections[sy as usize] {
                                if (0..6).any(|f| touches(&node.faces[f], &p.faces[f])) {
                                    for f in 0..6 {
                                        or(&mut exits[f], &p.faces[f]);
                                        exit_rects[f] = union(exit_rects[f], p.rects[f]);
                                    }
                                }
                            }
                        }
                    }
                }

                let rel = [dx, sy - cy, dz];
                let base = corner(dx, sy, dz);
                for (f, &(ox, oy, oz)) in DIRS.iter().enumerate() {
                    if exits[f] == EMPTY {
                        continue;
                    }
                    let along = rel[f / 2];
                    if (f % 2 == 0 && along > 0) || (f % 2 == 1 && along < 0) {
                        continue;
                    }
                    let (nx, ny, nz) = (dx + ox, sy + oy, dz + oz);
                    if nx * nx + nz * nz > r * r || ny < 0 || ny > ceiling {
                        continue;
                    }
                    let n = index(nx, ny, nz);
                    let exit = exits[f];
                    if self.node_of[n] != 0 {
                        let next = &mut self.nodes[self.node_of[n] as usize - 1];
                        let nr = next.rect;
                        if nr[0] <= rect[0] && nr[1] <= rect[1] && nr[2] >= rect[2] && nr[3] >= rect[3] {
                            or(&mut next.faces[f ^ 1], &exit);
                            continue;
                        }
                    }
                    let p = project(view_proj, base, f, exit_rects[f]);
                    let nr = [rect[0].max(p[0]), rect[1].max(p[1]), rect[2].min(p[2]), rect[3].min(p[3])];
                    if nr[0] > nr[2] || nr[1] > nr[3] {
                        continue;
                    }
                    if self.node_of[n] == 0 {
                        if !in_view(nx, ny, nz) {
                            continue;
                        }
                        self.nodes.push(Node { faces: [EMPTY; 6], rect: [f32::MAX, f32::MAX, f32::MIN, f32::MIN] });
                        self.node_of[n] = self.nodes.len() as u32;
                        self.buckets[d + 1].push(n as u32);
                    }
                    let next = &mut self.nodes[self.node_of[n] as usize - 1];
                    or(&mut next.faces[f ^ 1], &exit);
                    next.rect = [next.rect[0].min(nr[0]), next.rect[1].min(nr[1]), next.rect[2].max(nr[2]), next.rect[3].max(nr[3])];
                }
            }
            self.buckets[d] = bucket;
            d += 1;
        }
    }
}

fn project(view_proj: Mat4, base: Vec3, f: usize, cells: [u8; 4]) -> [f32; 4] {
    const ANYWHERE: [f32; 4] = [-1.0, -1.0, 1.0, 1.0];
    let plane = if f.is_multiple_of(2) { 0.0 } else { SECTION as f32 };
    let (u0, v0, u1, v1) = (cells[0] as f32, cells[1] as f32, cells[2] as f32 + 1.0, cells[3] as f32 + 1.0);
    let point = |u: f32, v: f32| base + match f / 2 {
        0 => Vec3::new(plane, v, u),
        1 => Vec3::new(u, plane, v),
        _ => Vec3::new(u, v, plane),
    };
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in [point(u0, v0), point(u1, v0), point(u0, v1), point(u1, v1)] {
        let c = view_proj * p.extend(1.0);
        if c.w <= 1e-3 {
            return ANYWHERE;
        }
        let (x, y) = (c.x / c.w, c.y / c.w);
        r = [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)];
    }
    const E: f32 = 2e-3;
    [r[0] - E, r[1] - E, r[2] + E, r[3] + E]
}
