use std::collections::HashMap;

use image::{Rgba, RgbaImage};

pub struct Atlas {
    pub image: RgbaImage,
    pub uvs: HashMap<String, [f32; 4]>
}

impl Atlas {
    pub fn load() -> Atlas {
        let mut atlas_image: image::ImageBuffer<image::Rgba<u8>, Vec<u8>> = RgbaImage::new(256, 256);
        let mut uvs = HashMap::new();
        let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir("assets/textures").unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "png"))
            .collect();
        paths.sort();
        for (i, path) in paths.iter().enumerate() {
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            let tx = i % 16;
            let ty = i / 16;
            let x = tx * 16;
            let y = ty * 16;
            let tile = image::open(path).unwrap().to_rgba8();
            image::imageops::replace(&mut atlas_image, &tile, x as i64, y as i64);
            uvs.insert(name, [x as f32 / 256.0, y as f32 / 256.0, (x as f32 + 16.0) / 256.0, (y as f32 + 16.0) / 256.0]);
        }
        Atlas { image: atlas_image, uvs }
    }
}

pub fn mipmaps(atlas: RgbaImage) -> Vec<RgbaImage> {
    let mut mm: Vec<RgbaImage> = Vec::new();
    let mut current = atlas;
    mm.push(current.clone());
    for _ in 0..4 {
        current = halve(&current);
        mm.push(current.clone());
    }
    mm
}

fn halve(img: &RgbaImage) -> RgbaImage {
    let w = img.width();
    let h = img.height();
    let mut out = RgbaImage::new(w / 2, h / 2);
    for x in 0..w / 2 {
        for y in 0..h / 2 {
            let p0 = img.get_pixel(x * 2, y * 2).0;
            let p1 = img.get_pixel(x * 2 + 1, y * 2).0;
            let p2 = img.get_pixel(x * 2, y * 2 + 1).0;
            let p3 = img.get_pixel(x * 2 + 1, y * 2 + 1).0;
            let r = ((p0[0] as u32 + p1[0] as u32 + p2[0] as u32 + p3[0] as u32) / 4) as u8;
            let g = ((p0[1] as u32 + p1[1] as u32 + p2[1] as u32 + p3[1] as u32) / 4) as u8;
            let b = ((p0[2] as u32 + p1[2] as u32 + p2[2] as u32 + p3[2] as u32) / 4) as u8;
            let a = ((p0[3] as u32 + p1[3] as u32 + p2[3] as u32 + p3[3] as u32) / 4) as u8;
            out.put_pixel(x, y, Rgba([r, g, b, a]));
        }
    }
    out
}