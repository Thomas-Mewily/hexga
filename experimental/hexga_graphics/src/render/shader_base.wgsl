// Put before the source of every `Shader`, which defines `fn fragment(in: Fragment) -> vec4<f32>`.

struct DrawUniform {
    camera: mat4x4<f32>,
    params: mat4x4<f32>,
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

fn sample_0(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_0, sampler_0, uv); }
fn sample_1(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_1, sampler_1, uv); }
fn sample_2(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_2, sampler_2, uv); }
fn sample_3(uv: vec2<f32>) -> vec4<f32> { return textureSample(texture_3, sampler_3, uv); }

// The parameter `index` of the draw call, from 0 to 3.
fn param(index: u32) -> vec4<f32> { return draw_uniform.params[index]; }

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv0: vec2<f32>,
    @location(3) uv1: vec2<f32>,
    @location(4) uv2: vec2<f32>,
    @location(5) uv3: vec2<f32>,
};

struct Fragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv0: vec2<f32>,
    @location(2) uv1: vec2<f32>,
    @location(3) uv2: vec2<f32>,
    @location(4) uv3: vec2<f32>,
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
    return out;
}

@fragment
fn fs_main(in: Fragment) -> @location(0) vec4<f32> {
    return fragment(in);
}

