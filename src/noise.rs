pub fn hash(x: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed;
    h ^= (x as u32).wrapping_mul(0xB37CA94F);
    h ^= (z as u32).wrapping_mul(0x82CBEF83);
    h ^= h >> 14;
    h = h.wrapping_mul(0x84AB3C4B);
    h ^= h >> 15;
    h = h.wrapping_mul(0xA8BB4F0D);
    h ^= h >> 13;
    h
}

fn gradient(ix: i32, iz: i32, seed: u32) -> (f32, f32) {
    let h = hash(ix, iz, seed);
    let angle = (h as f32 / u32::MAX as f32) * (std::f32::consts::TAU);
    (angle.cos(), angle.sin())
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

pub fn noise2d(x: f32, z: f32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let z0 = z.floor() as i32;
    let x1 = x0 + 1;
    let z1 = z0 + 1;
    let fx = x - x0 as f32;
    let fz = z - z0 as f32;

    let (g00x, g00z) = gradient(x0, z0, seed);
    let (g10x, g10z) = gradient(x1, z0, seed);
    let (g01x, g01z) = gradient(x0, z1, seed);
    let (g11x, g11z) = gradient(x1, z1, seed);

    let n00 = g00x * fx + g00z * fz;
    let n10 = g10x * (fx - 1.0) + g10z * fz;
    let n01 = g01x * fx + g01z * (fz - 1.0);
    let n11 = g11x * (fx - 1.0) + g11z * (fz - 1.0);

    let u = fade(fx);
    let v = fade(fz);
    let bottom = lerp(n00, n10, u);
    let top = lerp(n01, n11, u);
    lerp(bottom, top, v)
}

pub fn fbm(x: f32, z: f32, seed: u32, octaves: u32) -> f32 {
    let mut total = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    let mut max = 0.0;
    for i in 0..octaves {
        total += noise2d(x * frequency, z * frequency, seed + i) * amplitude;
        max += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    total / max
}