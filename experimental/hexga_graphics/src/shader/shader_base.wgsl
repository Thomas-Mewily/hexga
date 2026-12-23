// Put before the source of every `Shader`, which defines `fn fragment(in: Fragment) -> vec4<f32>`.

struct DrawUniform {
    camera: mat4x4<f32>,
    params: array<mat4x4<f32>, 2>,
    // The part of its gpu texture that each texture is (it can share it with other ones: an atlas), as the column `i`:
    // `(x, y, width, height)` from 0 to 1, from the top left corner.
    uv_rects: mat4x4<f32>,
    // How each texture is read outside of its uv from 0 to 1, in the first column: 0 clamp to the edge, 1 repeat, 2 mirror.
    // It is done here and not by the sampler (that clamps), because the texture is a part of the gpu texture.
    // The time is the first value of the second column (see `time`).
    uv_addresses: mat4x4<f32>,
};
@group(1) @binding(0)
var<uniform> draw_uniform: DrawUniform;

// The textures of the draw call, a white pixel for the ones it doesn't have.
@group(0) @binding(0) var texture_0: texture_2d<f32>;
@group(0) @binding(1) var texture_1: texture_2d<f32>;
@group(0) @binding(2) var texture_2: texture_2d<f32>;
@group(0) @binding(3) var texture_3: texture_2d<f32>;
@group(0) @binding(4) var sampler_0: sampler;
@group(0) @binding(5) var sampler_1: sampler;
@group(0) @binding(6) var sampler_2: sampler;
@group(0) @binding(7) var sampler_3: sampler;

// The uv of a texture (0, 0 is its top left pixel, 1, 1 the bottom right one) in its gpu texture.
fn texture_uv(rect: vec4<f32>, address: f32, uv: vec2<f32>) -> vec2<f32> {
    let clamped = clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let repeated = fract(uv);
    let mirrored = 1.0 - abs(1.0 - fract(uv * 0.5) * 2.0);
    let inside = select(select(clamped, repeated, address == 1.0), mirrored, address == 2.0);
    return rect.xy + inside * rect.zw;
}

fn sample_0(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_0, sampler_0, texture_uv(draw_uniform.uv_rects[0], draw_uniform.uv_addresses[0][0], uv)); }
fn sample_1(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_1, sampler_1, texture_uv(draw_uniform.uv_rects[1], draw_uniform.uv_addresses[0][1], uv)); }
fn sample_2(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_2, sampler_2, texture_uv(draw_uniform.uv_rects[2], draw_uniform.uv_addresses[0][2], uv)); }
fn sample_3(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_3, sampler_3, texture_uv(draw_uniform.uv_rects[3], draw_uniform.uv_addresses[0][3], uv)); }

// The parameter `index` of the draw call, from 0 to 5. The last two columns are padding.
fn param(index: u32) -> vec4<f32> { return draw_uniform.params[index / 4u][index % 4u]; }

// The time in seconds since the app started, for what moves: the same for every draw call of a frame.
fn time() -> f32 { return draw_uniform.uv_addresses[1].x; }

// Sign-preserving powers of cosine and sine. The exponent should be nonnegative.
fn pow_cos(x: f32, exponent: f32) -> f32 {
    let value = cos(x);
    return sign(value) * pow(abs(value), max(exponent, 0.0));
}

fn pow_sin(x: f32, exponent: f32) -> f32 {
    let value = sin(x);
    return sign(value) * pow(abs(value), max(exponent, 0.0));
}

// Radian waveforms: the CPU equivalents are in hexga_math.
fn sawtooth(angle: f32) -> f32 {
    return fract(angle / 6.28318530718 + 0.5) * 2.0 - 1.0;
}
fn triangle_wave(angle: f32) -> f32 {
    return 1.0 - 2.0 * abs(sawtooth(angle - 1.57079632679));
}
fn square_wave(angle: f32) -> f32 { return sign(sin(angle)); }
fn abs_pow_sin(angle: f32, exponent: f32) -> f32 { return pow(abs(sin(angle)), max(exponent, 0.0)); }
fn abs_pow_cos(angle: f32, exponent: f32) -> f32 { return pow(abs(cos(angle)), max(exponent, 0.0)); }
// settings: shape (sine/triangle/saw/square = 0/1/2/3), exponent, absolute blend, phase.
fn waveform(angle: f32, settings: vec4<f32>) -> f32 {
    let x = angle + settings.w;
    let shape = clamp(settings.x, 0.0, 3.0);
    var value = 0.0;
    if (shape < 1.0) { value = mix(sin(x), triangle_wave(x), shape); }
    else if (shape < 2.0) { value = mix(triangle_wave(x), sawtooth(x), shape - 1.0); }
    else { value = mix(sawtooth(x), square_wave(x), shape - 2.0); }
    let magnitude = pow(abs(value), max(settings.y, 0.0));
    return mix(sign(value) * magnitude, magnitude, clamp(settings.z, 0.0, 1.0));
}
// a: center.xy, dead zone, radius; b: falloff, radial/square blend, intensity, unused.
fn scalar_field(point: vec2<f32>, a: vec4<f32>, b: vec4<f32>) -> f32 {
    let delta = abs(point - a.xy);
    let distance = mix(length(delta), max(delta.x, delta.y), clamp(b.y, 0.0, 1.0));
    let dead = max(a.z, 0.0);
    let t = clamp((distance - dead) / max(a.w - dead, 0.00001), 0.0, 1.0);
    var weight = 1.0;
    if (b.x > 0.0) { weight = pow(1.0 - t, b.x); }
    else if (b.x < 0.0) { weight = pow(t, -b.x); }
    return weight * max(b.z, 0.0);
}

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv0: vec2<f32>,
    @location(3) uv1: vec2<f32>,
    @location(4) uv2: vec2<f32>,
    @location(5) uv3: vec2<f32>,
};

struct Fragment {
    // Invariant: the same geometry has the same depth with another shader, for `DepthTest::Equal`.
    @invariant @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv0: vec2<f32>,
    @location(2) uv1: vec2<f32>,
    @location(3) uv2: vec2<f32>,
    @location(4) uv3: vec2<f32>,
    @location(5) time: f32,
};

@vertex
fn vs_main(model: VertexInput) -> Fragment {
    var out: Fragment;
    out.clip_position = draw_uniform.camera * vec4<f32>(model.position, 1.0);
    out.color = model.color;
    out.uv0 = model.uv0;
    out.uv1 = model.uv1;
    out.uv2 = model.uv2;
    out.uv3 = model.uv3;
    out.time = time();
    return out;
}

@fragment
fn fs_main(in: Fragment) -> @location(0) vec4<f32> {
    return fragment(in);
}

