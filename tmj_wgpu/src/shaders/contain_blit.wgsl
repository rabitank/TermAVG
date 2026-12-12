struct VertexOutput {
    @builtin(position) gl_Position: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) Index: u32) -> VertexOutput {
    let vertex = vec2(f32((Index << 1u) & 2u), f32(Index & 2u));
    return VertexOutput(vec4(vertex * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0));
}

struct Uniforms {
    offset_scale: vec4<f32>,
    content_size: vec4<f32>,
}

@group(0) @binding(0) var Texture: texture_2d<f32>;
@group(0) @binding(1) var Sampler: sampler;
@group(0) @binding(2) var<uniform> uniforms: Uniforms;

@fragment
fn fs_main(@builtin(position) gl_Position: vec4<f32>) -> @location(0) vec4<f32> {
    let pos = gl_Position.xy;
    let content_px = (pos - uniforms.offset_scale.xy) / uniforms.offset_scale.z;
    let uv = content_px / uniforms.content_size.xy;
    let factor = select(2.2, 1.0, uniforms.content_size.z == 0.0);
    let sampled = textureSample(Texture, Sampler, uv);
    let color = pow(sampled, vec4(vec3(factor), 1.0));
    let in_bounds = content_px.x >= 0.0 && content_px.x < uniforms.content_size.x
        && content_px.y >= 0.0 && content_px.y < uniforms.content_size.y;
    return select(vec4(0.0, 0.0, 0.0, 1.0), color, in_bounds);
}
