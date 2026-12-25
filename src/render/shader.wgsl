const UNDERWATER: vec3<f32> = vec3(0.1, 0.25, 0.6);

struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec3<f32>,
    @location(1) depth: f32,
    @location(2) uv: vec2<f32>,
    @location(3) inside: vec3<f32>,
}

struct Camera {
    view_proj: mat4x4<f32>,
    position: vec4<f32>,
    fog: vec4<f32>,
    flash: array<vec4<f32>, 16>,
    sky: vec4<f32>,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

@vertex fn vertex (@location(0) data: vec2<u32>, @location(1) origin: vec2<i32>) -> VertexOutput {
    var ao_shade = array<f32, 4>(0.4, 0.5, 0.6, 1.0);
    var face_shade = array<f32, 6>(0.6, 0.6, 0.5, 1.0, 0.8, 0.8);
    let a = data.x;
    let local = vec3<f32>(f32(a & 31u), f32((a >> 10u) & 511u), f32((a >> 5u) & 31u));
    let position = vec3<f32>(f32(origin.x), 0.0, f32(origin.y)) + local;
    let corner = vec2<f32>(f32((a >> 19u) & 1u), f32((a >> 20u) & 1u));
    let sky = f32((a >> 26u) & 15u) / 15.0;
    let block = f32((data.y >> 8u) & 15u) / 15.0;
    let sky_b = sky / (4.0 - 3.0 * sky);
    let block_b = block / (4.0 - 3.0 * block);
    let lit = max(vec3<f32>(sky_b * camera.position.w), block_b * vec3<f32>(1.0, 0.82, 0.6));
    let shade = ao_shade[(a >> 21u) & 3u] * face_shade[(a >> 23u) & 7u];
    let tile = data.y & 255u;
    var normals = array<vec3<f32>, 6>(
        vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0),
        vec3(0.0, -1.0, 0.0), vec3(0.0, 1.0, 0.0),
        vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, 1.0),
    );
    var out: VertexOutput;
    out.position = camera.view_proj * vec4<f32>(position, 1.0);
    out.depth = distance(position, camera.position.xyz);
    out.colour = shade * max(lit, vec3<f32>(0.05));
    out.uv = (vec2<f32>(f32(tile & 15u), f32(tile >> 4u)) + corner) / 16.0;
    out.inside = position - normals[(a >> 23u) & 7u] * 0.5;
    return out;
}

@vertex fn vertex_line (@location(0) position: vec3<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = camera.view_proj * vec4<f32>(position, 1.0);
    out.depth = distance(position, camera.position.xyz);
    out.colour = vec3<f32>(0.0);
    out.uv = vec2<f32>(0.0);
    out.inside = vec3<f32>(0.0);
    return out;
}

@vertex fn vertex_entity(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) shade: f32) -> VertexOutput {
    var out: VertexOutput;
    out.position = camera.view_proj * vec4<f32>(position, 1.0);
    out.depth = distance(position, camera.position.xyz);
    out.uv = uv;
    out.colour = vec3<f32>(max(shade * camera.position.w, 0.05));
    out.inside = vec3<f32>(-1.0e9);
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    let fog = clamp((in.depth - camera.fog.x) / (camera.fog.y - camera.fog.x), 0.0, 1.0);
    let fog_colour = mix(camera.sky.rgb, UNDERWATER * camera.position.w, camera.fog.z);
    let texel = textureSample(atlas, atlas_sampler, in.uv);
    let base = mix(in.colour * texel.rgb, vec3<f32>(1.0), flash(in.inside));
    return vec4<f32>(mix(base, fog_colour, fog), 1.0);
}

@fragment fn fragment_water (in: VertexOutput) -> @location(0) vec4<f32> {
    let fog = clamp((in.depth - camera.fog.x) / (camera.fog.y - camera.fog.x), 0.0, 1.0);
    let fog_colour = mix(camera.sky.rgb, UNDERWATER * camera.position.w, camera.fog.z);
    let texel = textureSample(atlas, atlas_sampler, in.uv);
    return vec4(mix(in.colour * texel.rgb, fog_colour, fog), mix(0.8, 1.0, fog));
}

@fragment fn fragment_line() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}

fn flash(p: vec3<f32>) -> f32 {
    let b = floor(p);
    let n = u32(camera.fog.w);
    for (var i = 0u; i < n; i++) {
        if all(camera.flash[i].xyz == b) {
            return 0.6;
        }
    }
    return 0.0;
}