// The helpers of the effects (see `IShaderEffect`), after the source of each one. They are prefixed by `fx_`.

// The size of the first texture, in its pixels.
fn fx_texture_size() -> vec2<f32> {
    return max(vec2<f32>(textureDimensions(texture_0)) * draw_uniform.uv_rects[0].zw, vec2<f32>(1.0));
}

// One pixel of the first texture, in its uv.
fn fx_texel() -> vec2<f32> {
    return 1.0 / fx_texture_size();
}

// The width over the height of the first texture.
fn fx_aspect() -> f32 {
    let size = fx_texture_size();
    return size.x / size.y;
}

// How bright a linear color is, from 0 to 1.
fn fx_luminance(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// A linear color (the colors of a shader) to a perceptual one, close to what the eye sees: the steps are even there.
fn fx_to_perceptual(rgb: vec3<f32>) -> vec3<f32> {
    return sqrt(max(rgb, vec3<f32>(0.0)));
}

// The opposite of `fx_to_perceptual`.
fn fx_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return rgb * rgb;
}

// A pseudo random value from 0 to 1, the same for the same point.
fn fx_hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

// Two pseudo random values from 0 to 1.
fn fx_hash2(p: vec2<f32>) -> vec2<f32> {
    let h = fx_hash(p);
    return vec2<f32>(h, fx_hash(p + h + 17.17));
}

// A smooth noise from 0 to 1: random on the integers, interpolated between them.
fn fx_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let bottom = mix(fx_hash(i), fx_hash(i + vec2<f32>(1.0, 0.0)), u.x);
    let top = mix(fx_hash(i + vec2<f32>(0.0, 1.0)), fx_hash(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(bottom, top, u.y);
}

// A linear color of the rainbow, that loops every 1.
fn fx_rainbow(t: f32) -> vec3<f32> {
    let color = 0.5 + 0.5 * cos(6.2831853 * (t + vec3<f32>(0.0, 0.6667, 0.3333)));
    return color * color;
}

// The point `i` of `count`, evenly spread on a disk of radius 1 (a Vogel spiral).
fn fx_vogel(i: i32, count: i32) -> vec2<f32> {
    let radius = sqrt((f32(i) + 0.5) / f32(count));
    let angle = f32(i) * 2.3999632;
    return vec2<f32>(cos(angle), sin(angle)) * radius;
}

// What `fx_edge` compares: the perceptual color, and the alpha (a shape on a transparent texture has an edge).
fn fx_edge_value(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(fx_to_perceptual(color.rgb) * color.a, color.a);
}

// How much the first texture changes around `uv` (a Sobel filter on each channel), `spacing` apart in its uv: 0 when it is flat,
// 1 between black and white. Two colors as bright as each other have an edge too.
fn fx_edge(uv: vec2<f32>, spacing: vec2<f32>) -> f32 {
    var values = array<vec4<f32>, 9>();
    for (var i = 0; i < 9; i++) {
        let offset = vec2<f32>(f32(i % 3 - 1), f32(i / 3 - 1));
        values[i] = fx_edge_value(sample_0(uv + offset * spacing));
    }
    let x = (values[2] + 2.0 * values[5] + values[8]) - (values[0] + 2.0 * values[3] + values[6]);
    let y = (values[6] + 2.0 * values[7] + values[8]) - (values[0] + 2.0 * values[1] + values[2]);
    return sqrt(dot(x, x) + dot(y, y)) * 0.144;
}
