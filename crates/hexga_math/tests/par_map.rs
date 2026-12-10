//! Every type that can be mapped can also be mapped in the `Par*` way: the small ones (a vector, a rectangle...) in the
//! regular way.
use hexga_math::line::{LineOf, RayOf, SegmentOf};
use hexga_math::prelude::*;

fn has_every_par_map<T: ParMap + ParMapInto + ParMapZip + ParMapZipInto>() {}

#[test]
fn the_math_types_have_the_par_maps() {
    has_every_par_map::<Vec2>();
    has_every_par_map::<Vec3i>();
    has_every_par_map::<Vector<f32, 7>>();
    has_every_par_map::<[f32; 3]>();
    has_every_par_map::<Rectangle<Vec2>>();
    has_every_par_map::<MinMaxOf<Vec2>>();
    has_every_par_map::<LineOf<Vec2>>();
    has_every_par_map::<RayOf<Vec3>>();
    has_every_par_map::<SegmentOf<Vec2>>();
    has_every_par_map::<Mat4>();
    has_every_par_map::<Vec<u8>>();
}

#[test]
fn the_par_maps_of_the_small_types_are_the_regular_ones() {
    let a = vec3(1., 2., 3.);
    let b = vec3(10., 20., 30.);
    assert_eq!(a.par_map(|v| v * 2.), Map::map(a, |v| v * 2.));
    assert_eq!(a.par_map_into(|v| v as i32), a.map_into(|v| v as i32));
    assert_eq!(a.par_map_with(b, |x, y| x + y), a.map_with(b, |x, y| x + y));
    assert_eq!(Vec3::par_map_zip_into([a, b], |[x, y]| x * y), Vec3::map_zip_into([a, b], |[x, y]| x * y));

    let segment = SegmentOf(vec2(0., 1.), vec2(2., 3.));
    assert_eq!(segment.par_map(|p| p + Vec2::ONE), Map::map(segment, |p| p + Vec2::ONE));
}
