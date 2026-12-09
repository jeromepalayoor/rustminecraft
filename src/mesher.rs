use crate::{block::{BlockId, BlockInfo, Blocks}, chunk::{Chunk, HEIGHT, WIDTH}, vertex::Vertex};

pub fn build_mesh(chunk: &Chunk, blocks: &Blocks) -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut solid_count: i32 = 0;
    for x in 0..WIDTH {
        for z in 0..WIDTH {
            for y in 0..HEIGHT {
                let id: BlockId = chunk.get(x as i32, y as i32, z as i32);
                let info: &BlockInfo = blocks.get(id);
                if !info.solid {
                    continue;
                }
                solid_count += 1;
                if !blocks.get(chunk.get(x as i32, y as i32 + 1, z as i32)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32], colour: info.colour});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32], colour: info.colour});
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour});
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 0);
                    indices.push(base + 3);
                    indices.push(base + 1);
                    indices.push(base + 2);
                }
                if !blocks.get(chunk.get(x as i32, y as i32 - 1, z as i32)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32], colour: info.colour.map(|c| c * 0.5)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32], colour: info.colour.map(|c| c * 0.5)});
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.5)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.5)});
                    indices.push(base + 0);
                    indices.push(base + 1);
                    indices.push(base + 2);
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 3);
                }
                if !blocks.get(chunk.get(x as i32 + 1, y as i32, z as i32)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.6)});
                    indices.push(base + 0);
                    indices.push(base + 1);
                    indices.push(base + 2);
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 3);
                }
                if !blocks.get(chunk.get(x as i32 - 1, y as i32, z as i32)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.6)});
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.6)});
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 0);
                    indices.push(base + 3);
                    indices.push(base + 1);
                    indices.push(base + 2);
                }
                if !blocks.get(chunk.get(x as i32, y as i32, z as i32 + 1)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32 + 1.0], colour: info.colour.map(|c| c * 0.8)});
                    indices.push(base + 0);
                    indices.push(base + 1);
                    indices.push(base + 2);
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 3);
                }
                if !blocks.get(chunk.get(x as i32, y as i32, z as i32 - 1)).solid {
                    let base = vertices.len() as u32;
                    vertices.push(Vertex {position: [x as f32, y as f32, z as f32], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32, z as f32], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32, y as f32 + 1.0, z as f32], colour: info.colour.map(|c| c * 0.8)});
                    vertices.push(Vertex {position: [x as f32 + 1.0, y as f32 + 1.0, z as f32], colour: info.colour.map(|c| c * 0.8)});
                    indices.push(base + 2);
                    indices.push(base + 1);
                    indices.push(base + 0);
                    indices.push(base + 3);
                    indices.push(base + 1);
                    indices.push(base + 2);
                }
            }
        }
    }
    (vertices, indices)
}