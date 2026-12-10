use std::collections::HashMap;

use image::RgbaImage;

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
        current = image::imageops::resize(&current, current.width()/2, current.height()/2, image::imageops::FilterType::Triangle);
        mm.push(current.clone());
    }
    mm
}