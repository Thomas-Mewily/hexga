// Both textures are full camera renders. The circle is measured in pixels so it
// stays round on wide/tall windows; only its feather blends the two views.
fn fragment(in: Fragment) -> vec4<f32> {
    let progress = param(0).z;
    let old_view = sample_0(in.uv0);
    let new_view = sample_1(in.uv1);
    if progress <= 0.0 {
        return old_view * in.color;
    }
    if progress >= 1.0 {
        return new_view * in.color;
    }
    let size = param(1).xy;
    let center = param(0).xy * size;
    let farthest = max(center, size - center);
    let feather = 12.0;
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let radius = mix(-feather, length(farthest) + feather, eased);
    let distance = length(in.uv0 * size - center);
    let mask = 1.0 - smoothstep(radius - feather, radius + feather, distance);
    return mix(old_view, new_view, mask) * in.color;
}
