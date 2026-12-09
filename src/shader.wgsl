struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec3<f32>,
}

@group(0) @binding(0) var<uniform> camera: mat4x4<f32>;

@vertex fn vertex (@location(0) position: vec3<f32>, @location(1) colour: vec3<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = camera * vec4<f32>(position, 1.0);
    out.colour = colour;
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour, 1.0);
}