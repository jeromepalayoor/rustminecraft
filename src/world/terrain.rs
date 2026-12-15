use crate::{world::chunk::SEED, world::noise::fbm};

pub fn relief_at(wx: i32, wz: i32) -> f32 {
    let n: f32 = fbm(wx as f32 * 0.001, wz as f32 * 0.001, 294561u32.wrapping_mul(SEED), 3);
    smoothstep((n - 0.1) / 0.15)
}

pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}