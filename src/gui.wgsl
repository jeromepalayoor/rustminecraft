struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec4<f32>,
    @location(1) uv: vec2<f32>,
}

@group(0) @binding(0) var gui: texture_2d<f32>;
@group(0) @binding(1) var gui_sampler: sampler;

@vertex fn vertex (@location(0) position: vec2<f32>, @location(1) colour: vec4<f32>, @location(2) uv: vec2<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.colour = colour;
    out.uv = uv;
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(gui, gui_sampler, in.uv);
    return texel * in.colour;
}