use crate::{block::{BlockId, BlockInfo, Blocks}, chunk::{Chunk, HEIGHT, WIDTH}, vertex::Vertex, world::World};

pub fn build_mesh(chunk: &Chunk, world: &World, blocks: &Blocks) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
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
                if !blocks.get(chunk.get(lx, ly + 1, lz)).solid {
                    add_face(&mut vertices, &mut indices,   [
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], info.colour, true);
                }
                if !blocks.get(chunk.get(lx, ly - 1, lz)).solid {
                    add_face(&mut vertices, &mut indices, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0]
                    ], info.colour.map(|c| c * 0.5), false);
                }
                if !blocks.get(if x == WIDTH - 1 {world.get_block(wx + 1, wy, wz)} else {chunk.get(lx + 1, ly, lz)}).solid {
                    add_face(&mut vertices, &mut indices, [
                        [fx + 1.0, fy, fz],
                        [fx + 1.0, fy + 1.0, fz],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], info.colour.map(|c| c * 0.6), false);
                }
                if !blocks.get(if x == 0 {world.get_block(wx - 1, wy, wz)} else {chunk.get(lx - 1, ly, lz)}).solid {
                    add_face(&mut vertices, &mut indices, [
                        [fx, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0]
                    ], info.colour.map(|c| c * 0.6), true);
                }
                if !blocks.get(if z == WIDTH - 1 {world.get_block(wx, wy, wz + 1)} else {chunk.get(lx, ly, lz + 1)}).solid {
                    add_face(&mut vertices, &mut indices, [
                        [fx, fy, fz + 1.0],
                        [fx + 1.0, fy, fz + 1.0],
                        [fx, fy + 1.0, fz + 1.0],
                        [fx + 1.0, fy + 1.0, fz + 1.0]
                    ], info.colour.map(|c| c * 0.8), false);
                }
                if !blocks.get(if z == 0 {world.get_block(wx, wy, wz - 1)} else {chunk.get(lx, ly, lz - 1)}).solid {
                    add_face(&mut vertices, &mut indices, [
                        [fx, fy, fz],
                        [fx + 1.0, fy, fz],
                        [fx, fy + 1.0, fz],
                        [fx + 1.0, fy + 1.0, fz]
                    ], info.colour.map(|c| c * 0.8), true);
                }
            }
        }
    }
    (vertices, indices)
}

fn add_face(vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>, corners: [[f32; 3]; 4], colour: [f32; 3], flip: bool) {
    let base = vertices.len() as u32;
    vertices.push(Vertex {position: corners[0], colour});
    vertices.push(Vertex {position: corners[1], colour});
    vertices.push(Vertex {position: corners[2], colour});
    vertices.push(Vertex {position: corners[3], colour});
    if flip {
        indices.push(base + 2);
        indices.push(base + 1);
        indices.push(base + 0);
        indices.push(base + 3);
        indices.push(base + 1);
        indices.push(base + 2);
    } else {
        indices.push(base + 0);
        indices.push(base + 1);
        indices.push(base + 2);
        indices.push(base + 2);
        indices.push(base + 1);
        indices.push(base + 3);
    }
}