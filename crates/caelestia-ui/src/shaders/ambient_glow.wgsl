struct GlowUniforms {
    bounds: vec4<f32>,
    color: vec4<f32>,
    falloff: f32,
    intensity: f32,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> g: GlowUniforms;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(pos[idx], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let center = g.bounds.xy + g.bounds.zw * 0.5;
    let half_size = max(g.bounds.zw * 0.5, vec2<f32>(1.0, 1.0));
    let norm = (frag_coord.xy - center) / half_size;
    let dist = length(norm);
    let glow = exp(-dist * dist * max(g.falloff, 0.1)) * g.intensity * g.color.a;
    return vec4<f32>(g.color.rgb, clamp(glow, 0.0, 1.0));
}
