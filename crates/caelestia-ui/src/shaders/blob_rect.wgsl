struct Uniforms {
    bounds: vec4<f32>,
    color: vec4<f32>,
    radius: f32,
    deform: f32,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(pos[idx], 0.0, 1.0);
}

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let center = u.bounds.xy + u.bounds.zw * 0.5;
    let half_size = u.bounds.zw * 0.5;
    let p = frag_coord.xy - center;
    let wave = sin(p.x * 0.05) * u.deform;
    let d = sd_rounded_box(p + vec2<f32>(0.0, wave), half_size, u.radius);
    let alpha = (1.0 - smoothstep(-1.0, 1.0, d)) * u.color.a;
    let rgb = vec3<f32>(
        select(pow((u.color.r + 0.055) / 1.055, 2.4), u.color.r / 12.92, u.color.r <= 0.04045),
        select(pow((u.color.g + 0.055) / 1.055, 2.4), u.color.g / 12.92, u.color.g <= 0.04045),
        select(pow((u.color.b + 0.055) / 1.055, 2.4), u.color.b / 12.92, u.color.b <= 0.04045),
    );
    return vec4<f32>(rgb, alpha);
}
