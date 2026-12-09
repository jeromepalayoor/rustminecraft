const FOG_START: f32 = 200.0;
const FOG_END: f32 = 400.0;
const SKY: vec3<f32> = vec3<f32>(0.2, 0.5, 0.9);

struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec3<f32>,
    @location(1) depth: f32,
}

@group(0) @binding(0) var<uniform> camera: mat4x4<f32>;

@vertex fn vertex (@location(0) position: vec3<f32>, @location(1) colour: vec3<f32>) -> VertexOutput {
    let clip = camera * vec4<f32>(position, 1.0);
    var out: VertexOutput;
    out.position = clip;
    out.depth = clip.w;
    out.colour = colour;
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    let fog = clamp((in.depth - FOG_START) / (FOG_END - FOG_START), 0.0, 1.0);
    return vec4<f32>(mix(in.colour, SKY, fog), 1.0);
}