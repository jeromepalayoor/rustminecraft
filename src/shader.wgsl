struct VertexOutput { 
    @builtin(position) position: vec4<f32>,
    @location(0) colour: vec3<f32>,
}

@vertex fn vertex (@builtin(vertex_index) v: u32) -> VertexOutput {
    var positions: array<vec2<f32>, 4> = array<vec2<f32>, 4>(vec2<f32>(-0.5, 0.5), vec2<f32>(-0.5, -0.5), vec2<f32>(0.5, 0.5), vec2<f32>(0.5, -0.5));
    var colours: array<vec3<f32>, 4> = array<vec3<f32>, 4>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 1.0));
    var out: VertexOutput;
    out.position = vec4<f32>(positions[v], 0.0, 1.0);
    out.colour = colours[v];
    return out;
}

@fragment fn fragment (in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour, 1.0);
}