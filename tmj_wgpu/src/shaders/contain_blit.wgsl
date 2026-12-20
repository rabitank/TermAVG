struct VertexOutput {
    @builtin(position) gl_Position: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return VertexOutput(vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0));
}

struct Uniforms {
    // 内容在 surface 上的目标矩形 (x, y, w, h)，单位物理像素
    dest: vec4<f32>,
    // params.x: 1 = surface 是 sRGB
    params: vec4<f32>,
}

@group(0) @binding(0) var Texture: texture_2d<f32>;
@group(0) @binding(1) var Sampler: sampler;
@group(0) @binding(2) var<uniform> uniforms: Uniforms;

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = (pos.xy - uniforms.dest.xy) / uniforms.dest.zw;
    let in_bounds = uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0;
    let clamped = clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let sampled = textureSample(Texture, Sampler, clamped);
    let factor = select(1.0, 2.2, uniforms.params.x > 0.5);
    let color = pow(sampled, vec4<f32>(vec3<f32>(factor), 1.0));
    return select(vec4<f32>(0.0, 0.0, 0.0, 1.0), color, in_bounds);
}
