const SKY: vec3<f32> = vec3<f32>(0.2, 0.5, 0.9);
const UNDERWATER: vec3<f32> = vec3(0.1, 0.25, 0.6);

struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec3<f32>,
    @location(1) depth: f32,
    @location(2) uv: vec2<f32>,
}

struct Camera {
    view_proj: mat4x4<f32>,
    position: vec4<f32>,
    fog: vec4<f32>,
}

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

@vertex fn vertex (@location(0) position: vec3<f32>, @location(1) colour: vec3<f32>, @location(2) uv: vec2<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = camera.view_proj * vec4<f32>(position, 1.0);
    out.depth = distance(position, camera.position.xyz);
    out.colour = colour;
    out.uv = uv;
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    let fog = clamp((in.depth - camera.fog.x) / (camera.fog.y - camera.fog.x), 0.0, 1.0);
    let fog_colour = mix(SKY, UNDERWATER, camera.fog.z);
    let texel = textureSample(atlas, atlas_sampler, in.uv);
    return vec4<f32>(mix(in.colour * texel.rgb, fog_colour, fog), 1.0);
}

@fragment fn fragment_water (in: VertexOutput) -> @location(0) vec4<f32> {
    let fog = clamp((in.depth - camera.fog.x) / (camera.fog.y - camera.fog.x), 0.0, 1.0);
    let fog_colour = mix(SKY, UNDERWATER, camera.fog.z);
    let texel = textureSample(atlas, atlas_sampler, in.uv);
    return vec4(mix(in.colour * texel.rgb, fog_colour, fog), mix(0.8, 1.0, fog));
}

@fragment fn fragment_line() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}