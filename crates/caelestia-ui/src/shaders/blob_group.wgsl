struct BlobRectUniform {
    bounds: vec4<f32>,
    radii: vec4<f32>,
    deform: vec4<f32>,
};

struct BlobGroupUniforms {
    screen_size: vec2<f32>,
    smoothing: f32,
    rect_count: u32,
    color: vec4<f32>,
    inverted_borders: vec4<f32>,
    inverted_params: vec4<f32>,
    rects: array<BlobRectUniform, 16>,
};

@group(0) @binding(0)
var<uniform> u: BlobGroupUniforms;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(pos[idx], 0.0, 1.0);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.001 {
        return min(a, b);
    }
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r4: vec4<f32>) -> f32 {
    let rx = select(r4.xy, r4.zw, p.x > 0.0);
    let r = select(rx.x, rx.y, p.y > 0.0);
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

@fragment
fn fs_main(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    var d: f32 = 1e6;

    if u.inverted_params.y > 0.5 {
        let bl = u.inverted_borders.x;
        let br = u.inverted_borders.y;
        let bt = u.inverted_borders.z;
        let bb = u.inverted_borders.w;
        let inner_pos = vec2<f32>(bl, bt);
        let inner_size = max(u.screen_size - vec2<f32>(bl + br, bt + bb), vec2<f32>(1.0));
        let inner_center = inner_pos + inner_size * 0.5;
        let inner_half = inner_size * 0.5;
        let r = u.inverted_params.x;
        let d_inner = sd_rounded_box_4(frag_coord.xy - inner_center, inner_half, vec4<f32>(r));
        d = -d_inner;
    }

    let count = min(u.rect_count, 16u);
    for (var i: u32 = 0u; i < count; i = i + 1u) {
        let rect = u.rects[i];
        let center = rect.bounds.xy + rect.bounds.zw * 0.5;
        let half_size = rect.bounds.zw * 0.5;
        let p = frag_coord.xy - center;
        let inv_dm = mat2x2<f32>(rect.deform.xy, rect.deform.zw);
        let p_deformed = inv_dm * p;
        let d_rect = sd_rounded_box_4(p_deformed, half_size, rect.radii);
        d = smin(d, d_rect, u.smoothing);
    }

    let alpha = (1.0 - smoothstep(-1.0, 1.0, d)) * u.color.a;
    let rgb = srgb_to_linear(u.color.rgb);
    return vec4<f32>(rgb, alpha);
}

fn srgb_to_linear_c(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_c(c.r),
        srgb_to_linear_c(c.g),
        srgb_to_linear_c(c.b),
    );
}
