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

fn gradient3d(ix: i32, iy: i32, iz: i32, seed: u32) -> (f32, f32, f32) {
    let h = hash(ix, iz, seed ^ (iy as u32).wrapping_mul(2654435761));
    let to_unit = |bits: u32| (bits & 0x3FF) as f32 / 1023.0 * 2.0 - 1.0;
    (to_unit(h), to_unit(h >> 10), to_unit(h >> 20))
}

pub fn noise3d(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let z0 = z.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let fz = z - z0 as f32;

    let corner = |dx: i32, dy: i32, dz: i32| {
        let (gx, gy, gz) = gradient3d(x0 + dx, y0 + dy, z0 + dz, seed);
        gx * (fx - dx as f32) + gy * (fy - dy as f32) + gz * (fz - dz as f32)
    };

    let u = fade(fx);
    let v = fade(fy);
    let w = fade(fz);

    let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), u);
    let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), u);
    let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), u);
    let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), u);

    let y0v = lerp(x00, x10, v);
    let y1v = lerp(x01, x11, v);

    lerp(y0v, y1v, w)
}
pub struct ChunkNoise3d {
    freq: f32,
    lo: (i32, i32, i32),
    size: (usize, usize),
    grads: Vec<(f32, f32, f32)>,
}

impl ChunkNoise3d {
    pub fn new(x_min: i32, x_max: i32, y_max: i32, z_min: i32, z_max: i32, freq: f32, seed: u32) -> Self {
        let lo = ((x_min as f32 * freq).floor() as i32, 0, (z_min as f32 * freq).floor() as i32);
        let hi = ((x_max as f32 * freq).floor() as i32 + 1, (y_max as f32 * freq).floor() as i32 + 1, (z_max as f32 * freq).floor() as i32 + 1);
        let size = ((hi.0 - lo.0 + 1) as usize, (hi.2 - lo.2 + 1) as usize);
        let mut grads = Vec::with_capacity(size.0 * size.1 * (hi.1 + 1) as usize);
        for iy in lo.1..=hi.1 {
            for iz in lo.2..=hi.2 {
                for ix in lo.0..=hi.0 {
                    grads.push(gradient3d(ix, iy, iz, seed));
                }
            }
        }
        ChunkNoise3d { freq, lo, size, grads }
    }

    pub fn get(&self, wx: i32, y: i32, wz: i32) -> f32 {
        let (x, y, z) = (wx as f32 * self.freq, y as f32 * self.freq, wz as f32 * self.freq);
        let x0 = x.floor() as i32;
        let y0 = y.floor() as i32;
        let z0 = z.floor() as i32;
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let fz = z - z0 as f32;

        let corner = |dx: i32, dy: i32, dz: i32| {
            let i = ((y0 + dy - self.lo.1) as usize * self.size.1 + (z0 + dz - self.lo.2) as usize) * self.size.0 + (x0 + dx - self.lo.0) as usize;
            let (gx, gy, gz) = self.grads[i];
            gx * (fx - dx as f32) + gy * (fy - dy as f32) + gz * (fz - dz as f32)
        };

        let u = fade(fx);
        let v = fade(fy);
        let w = fade(fz);

        let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), u);
        let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), u);
        let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), u);
        let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), u);

        let y0v = lerp(x00, x10, v);
        let y1v = lerp(x01, x11, v);

        lerp(y0v, y1v, w)
    }
}