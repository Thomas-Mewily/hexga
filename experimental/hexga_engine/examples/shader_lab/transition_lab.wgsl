// One procedural material with three very different parameter presets.
fn material(uv: vec2<f32>, settings: vec4<f32>, tint: vec3<f32>) -> vec3<f32> {
    let p = (uv - 0.5) * vec2<f32>(param(1).z, 1.0);
    let clock = param(1).y;
    let coordinate = mix(p.x, length(p), settings.y);
    let distortion = sin(p.y * 9.0 + clock) * settings.z;
    let wave = 0.5 + 0.5 * sin((coordinate + distortion) * settings.x - clock * settings.w);
    let bands = smoothstep(0.25, 0.75, wave);
    return mix(tint * 0.06, tint, bands);
}

fn fragment(in: Fragment) -> vec4<f32> {
    let weights = param(0).xyz;
    let a = vec4<f32>(18.0, 0.0, 0.025, 0.7);
    let b = vec4<f32>(42.0, 1.0, 0.0, -1.0);
    let c = vec4<f32>(28.0, 0.35, 0.22, 1.8);
    let cyan = vec3<f32>(0.06, 0.85, 0.75);
    let amber = vec3<f32>(1.0, 0.38, 0.045);
    let violet = vec3<f32>(0.52, 0.14, 1.0);
    var color: vec3<f32>;
    if param(1).x < 0.5 {
        // Lerp the evaluated colors: old patterns remain visible as they fade.
        color = material(in.uv0, a, cyan) * weights.x
              + material(in.uv0, b, amber) * weights.y
              + material(in.uv0, c, violet) * weights.z;
    } else {
        // Lerp the inputs: a single pattern changes shape, frequency and tint.
        let settings = a * weights.x + b * weights.y + c * weights.z;
        let tint = cyan * weights.x + amber * weights.y + violet * weights.z;
        color = material(in.uv0, settings, tint);
    }
    return vec4<f32>(color, 1.0) * in.color;
}
