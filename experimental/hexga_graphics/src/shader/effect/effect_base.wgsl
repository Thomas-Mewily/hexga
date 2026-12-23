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

// The bends of a crumpled foil: a noise from about -0.5 to 0.5, on several scales, warped by itself. `p` in its cells: about one
// fold for each.
fn fx_crumple(p: vec2<f32>) -> f32 {
    let warp = vec2<f32>(fx_noise(p + 1.7), fx_noise(p + vec2<f32>(9.2, 3.1))) - 0.5;
    let q = p + warp * 1.6;
    return (fx_noise(q) + 0.5 * fx_noise(q * 2.13 + 4.1) + 0.25 * fx_noise(q * 4.37 + 7.3)) / 1.75 - 0.5;
}

// The light of a star of 4 rays, at `p` from its center in pixels: its rays are `radius` pixels long. 2 at its center. Its rays
// are at least about a pixel wide, so a small star doesn't vanish between the pixels.
fn fx_star(p: vec2<f32>, radius: f32) -> f32 {
    let a = abs(p);
    let r = max(radius, 0.5);
    let width = max(r * 0.04, 0.6);
    let rays = exp(-min(a.x, a.y) / width) * pow(max(1.0 - max(a.x, a.y) / r, 0.0), 2.0);
    let core = exp(-dot(p, p) / max(r * r * 0.025, 0.5));
    let halo = 0.3 * exp(-dot(p, p) / max(r * r * 0.12, 1.0));
    return rays + core * 0.75 + halo;
}

// The light of twinkling stars at `uv` (see `Stars`): about `count` of them, on a grid of `grid` cells by side (from 1 to 64),
// `sizes` the shortest and the longest of their rays in pixels. They twinkle `speed` radians each second, with the `wave` of
// `waveform`.
fn fx_stars(uv: vec2<f32>, count: f32, grid: f32, sizes: vec2<f32>, speed: f32, wave: vec4<f32>) -> f32 {
    let cells = clamp(grid, 1.0, 64.0);
    let size = fx_texture_size();
    let cell = floor(uv * cells);
    var light = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = cell + vec2<f32>(f32(x), f32(y));
            if (any(id < vec2<f32>(0.0)) || any(id >= vec2<f32>(cells))) { continue; }
            if (fx_hash(id + 19.0) > clamp(count, 0.0, 4096.0) / (cells * cells)) { continue; }
            let random = fx_hash(id);
            let center = (id + 0.15 + fx_hash2(id) * 0.7) / cells;
            // At most a cell: its rays stay in the cells around it.
            let radius = clamp(mix(max(sizes.x, 0.1), max(sizes.y, sizes.x), random), 0.1, max(min(size.x, size.y) / cells, 0.1));
            let twinkle = max(waveform(time() * speed + random * 6.2831853, wave), 0.0);
            light += fx_star((uv - center) * size, radius) * twinkle;
        }
    }
    return light;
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
