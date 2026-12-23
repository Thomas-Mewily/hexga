use super::*;

/// The position and the color of the vertices drawn by `drawable`.
fn vertices(builder: &mut ImmediateRenderBuilder, drawable: impl Drawable<ImmediateRenderBuilder>) -> Vec<(Vec2, Color)> {
    let before = builder.render.geometry.vertices().len();
    drawable.draw_in(builder);
    builder.render.geometry.vertices()[before..].iter().map(|vertex| (vec2(vertex.pos.x, vertex.pos.y), vertex.color)).collect()
}

/// The min x, min y, max x, and max y.
fn bounds(vertices: &[(Vec2, Color)]) -> [float; 4] {
    let mut bounds = [float::INFINITY, float::INFINITY, float::NEG_INFINITY, float::NEG_INFINITY];
    for (pos, _) in vertices {
        bounds = [float::min(bounds[0], pos.x), float::min(bounds[1], pos.y), float::max(bounds[2], pos.x), float::max(bounds[3], pos.y)];
    }
    bounds
}

#[track_caller]
fn assert_near(value: [float; 4], expected: [float; 4]) {
    assert!(value.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-3), "{value:?} instead of {expected:?}");
}

#[test]
fn a_shape_uses_the_current_color_and_thickness() {
    let mut builder = ImmediateRenderBuilder::default();
    Drawable::draw_in(&(Color::RED, LineThickness(0.5)), &mut builder);
    let segment = vertices(&mut builder, Segment2::new(vec2(0., 1.), vec2(4., 1.)));
    assert!(segment.iter().all(|(_, color)| *color == Color::RED));
    assert_near(bounds(&segment), [0., 0.75, 4., 1.25]);

    // With a color, of any type.
    let circle = vertices(&mut builder, DrawCircle::new(vec2(0., 0.), 1.).with_color(RgbaU8::GREEN));
    assert!(circle.iter().all(|(_, color)| *color == Color::GREEN));
    assert_eq!(builder.color(), Color::RED);

    // In integers too.
    let rect = vertices(&mut builder, (RgbaU8::BLUE, rect2i(1, 2, 3, 4)));
    assert!(rect.iter().all(|(_, color)| *color == Color::BLUE));
    assert_near(bounds(&rect), [1., 2., 4., 6.]);
}

#[test]
fn push_pop_and_dup_restore_the_state() {
    let mut builder = ImmediateRenderBuilder::default();
    let edge = Edge::<Vec2>::new(vec2(0., 0.), vec2(1., 0.));
    let drawn = vertices(
        &mut builder,
        (
            Color::GREEN,
            DrawPush((Color::RED, LineThickness(0.2))),
            edge,
            DrawPop::<(Color, LineThickness)>::new(),
            edge,
            (DrawDup::<Color>::new(), Color::BLUE, edge, DrawPop::<Color>::new()),
            DrawWith::new(Color::CYAN, edge),
            edge,
        ),
    );
    let colors: Vec<_> = drawn.iter().step_by(4).map(|(_, color)| *color).collect();
    assert_eq!(colors, [Color::RED, Color::GREEN, Color::BLUE, Color::CYAN, Color::GREEN]);
    assert_near(bounds(&drawn[..4]), [0., -0.1, 1., 0.1]);
    assert_eq!(LineThickness(builder.thickness()), LineThickness::initial());

    Drawable::draw_in(&(Sampler::NEAREST, DrawPush(None::<Sampler>)), &mut builder);
    assert_eq!(builder.sampler(), None);
    DrawPop::<Sampler>::new().draw_in(&mut builder);
    assert_eq!(builder.sampler(), Some(Sampler::NEAREST));
}

#[test]
fn the_color_mix_changes_the_drawn_color_and_not_the_wished_one() {
    let mut builder = ImmediateRenderBuilder::default();
    let rect = rect2(0., 0., 1., 1.);
    let red = |alpha: float| Color::rgba(1., 0., 0., alpha);
    #[track_caller]
    fn assert_drawn(pen: &mut ImmediateRenderBuilder, drawable: impl Drawable<ImmediateRenderBuilder>, expected: Color) {
        for (_, color) in vertices(pen, drawable) {
            let near = |a: float, b: float| (a - b).abs() < 1e-4;
            assert!(near(color.r, expected.r) && near(color.g, expected.g) && near(color.b, expected.b) && near(color.a, expected.a), "{color:?} instead of {expected:?}");
        }
    }

    builder.push_color(Color::RED);
    assert_eq!(builder.color_mix(), ColorMix::IDENTITY);
    builder.scope_opacity_fn(0.5, |pen| {
        assert_eq!((pen.color(), pen.mixed_color()), (Color::RED, red(0.5)));
        assert_drawn(pen, rect, red(0.5));
        // Nested: added to the current one, then restored.
        pen.scope_opacity_fn(0.5, |pen| assert_drawn(pen, rect, red(0.25)));
        assert_drawn(pen, rect.with_opacity(0.5), red(0.25));
        // A copy is not added again.
        pen.dup_color_mix();
        assert_eq!(pen.mixed_color(), red(0.5));
        pen.pop_color_mix();

        // Applied once to every shape, with or without its own color.
        assert_drawn(pen, rect.with_color(Color::RED).with_opacity(0.5), red(0.25));
        assert_drawn(pen, DrawOutline::new(rect).with_thickness(0.1).with_color(Color::RED), red(0.5));
        assert_drawn(pen, DrawTriangle::new(vec2(0., 0.), vec2(1., 0.), vec2(0., 1.)).with_color(Color::RED), red(0.5));
        assert_drawn(pen, DashedLine::new(Segment2::new(vec2(0., 0.), vec2(1., 0.))), red(0.5));
        assert_drawn(pen, DrawTransformed::new(Mat3::IDENTITY, rect), red(0.5));

        // Replaced, not added.
        pen.set_color_mix(ColorMix::IDENTITY);
        assert_drawn(pen, rect, Color::RED);
    });
    assert_eq!(builder.color_mix(), ColorMix::IDENTITY);

    assert_drawn(&mut builder, rect.with_hue(120.degree()), Color::GREEN);
    assert_drawn(&mut builder, rect.with_hue(-(120.0f32.degree())), Color::BLUE);
    assert_drawn(&mut builder, rect.with_white(0.5), Color::rgba(1., 0.5, 0.5, 1.));
    assert_drawn(&mut builder, rect.with_black(0.5), Color::rgba(0.5, 0., 0., 1.));
    assert_drawn(&mut builder, rect.with_color(Color::WHITE).with_tint(Color::rgba(0., 1., 0., 0.5)), Color::rgba(0., 1., 0., 0.5));

    assert_drawn(&mut builder, rect.with_saturation(0.), Color::rgba(0.2126, 0.2126, 0.2126, 1.));
    assert_drawn(&mut builder, rect.with_color(Color::GRAY).with_saturation(0.), Color::GRAY);
    assert_drawn(&mut builder, rect.with_saturation(1.5), Color::rgba(1.3937, 0., 0., 1.));
    // As seen, `0.04` is `0.2` and `0.49` is `0.7`: around `0.5`, then linear again.
    let color = rect.with_color(Color::rgba(0.04, 0.49, 0.25, 0.5));
    assert_drawn(&mut builder, color.with_contrast(1.5), Color::rgba(0.0025, 0.64, 0.25, 0.5));
    assert_drawn(&mut builder, color.with_contrast(0.), Color::rgba(0.25, 0.25, 0.25, 0.5));
    assert_drawn(&mut builder, color.with_brightness(0.1), Color::rgba(0.09, 0.64, 0.36, 0.5));
    assert_drawn(&mut builder, color.with_brightness(-1.), Color::rgba(0., 0., 0., 0.5));
    builder.scope_saturation_fn(0.5, |pen| assert_eq!(pen.color_mix().mix(ColorMix::saturation(0.5)).saturation, 0.25));

    let (a, b): (ColorMix, ColorMix) = (ColorMix::white(0.5).with_hue(30.degree()).with_contrast(2.).with_brightness(0.25), ColorMix::white(0.5).with_black(0.25).with_opacity(0.5));
    assert_eq!(a.mix(b), b.mix(a));
    assert_eq!(a.mix(b).white, 0.75);
    assert_eq!(a.mix(ColorMix::IDENTITY), a);
    // In another precision.
    assert_eq!(ColorMix::<f64>::white(0.5).with_opacity(0.5).apply(Rgba::RED), Rgba::rgba(1., 0.5, 0.5, 0.5));
    // The mix never splits a draw call.
    assert_eq!(builder.render.draw_call.len(), 1);
}

#[test]
fn the_blend_mode_is_a_stack() {
    let mut builder = ImmediateRenderBuilder::default();
    let rect = rect2(0., 0., 1., 1.);
    rect.draw_in(&mut builder);
    builder.scope_blend_mode_fn(BlendMode::ADDITIVE, |pen| {
        assert_eq!((pen.blend_mode(), pen.render_state().blend_mode), (BlendMode::ADDITIVE, BlendMode::ADDITIVE));
        rect.draw_in(pen);
        // The other settings don't change the blend mode.
        pen.set_cull_mode(CullMode::None);
        rect.draw_in(pen);
    });
    rect.with(BlendMode::OPAQUE).draw_in(&mut builder);
    rect.draw_in(&mut builder);
    let modes: Vec<_> = builder.render.draw_call.iter().map(|call| call.param.render_state.blend_mode).collect();
    assert_eq!(modes, [BlendMode::ALPHA, BlendMode::ADDITIVE, BlendMode::ADDITIVE, BlendMode::OPAQUE, BlendMode::ALPHA]);

    builder.set_render_state(RenderState { blend_mode: BlendMode::OPAQUE, ..Default::default() });
    assert_eq!(builder.blend_mode(), BlendMode::OPAQUE);
}

#[test]
fn an_infinite_line_covers_the_viewport() {
    let mut builder = ImmediateRenderBuilder::default();
    builder.set_matrix(Mat4::IDENTITY);
    builder.set_thickness(0.1);
    let [left, _, right, _] = bounds(&vertices(&mut builder, Line2::new(vec2(100., 0.5), vec2(101., 0.5))));
    assert!(left <= -1. && right >= 1. && right < 10., "{left} {right}");

    let ray = Ray2::new(vec2(0.5, 0.), vec2(0.5, -0.01));
    let [_, bottom, _, top] = bounds(&vertices(&mut builder, ray));
    assert!(bottom <= -1. && bottom > -10. && top == 0., "{bottom} {top}");

    // Not visible: nothing to draw, instead of something infinite.
    assert_eq!(vertices(&mut builder, Line2::new(vec2(0., 50.), vec2(1., 50.))), []);
    assert_eq!(vertices(&mut builder, Ray2::new(vec2(50., 0.), vec2(51., 0.))), []);
    assert_eq!(vertices(&mut builder, Line2::new(vec2(0., 0.), vec2(0., 0.))), []);
    let dashes = vertices(&mut builder, DashedLine::new(Line2::new(vec2(0., 0.), vec2(1., 0.))));
    assert!(dashes.len() > 4 && dashes.len() < 1000);
}

#[test]
fn an_outline_is_centered_on_the_edges_with_sharp_corners() {
    let mut builder = ImmediateRenderBuilder::default();
    let rect = rect2(0., 0., 4., 2.);
    let outline = vertices(&mut builder, DrawOutline::new(rect).with_thickness(0.5).with_color(Color::RED));
    assert_near(bounds(&outline), [-0.25, -0.25, 4.25, 2.25]);
    for corner in [vec2(0.25, 0.25), vec2(4.25, 2.25)] {
        assert!(outline.iter().any(|(pos, _)| (*pos - corner).x.abs() + (*pos - corner).y.abs() < 1e-4), "{outline:?}");
    }
}

#[test]
fn a_polygon_is_visible_whatever_its_winding() {
    let mut builder = ImmediateRenderBuilder::default();
    let [a, b, c] = [vec2(0., 0.), vec2(1., 0.), vec2(0., 1.)];
    Drawable::draw_in(&(Triangle::<Vec2>::new(a, b, c), DrawTriangle::new(a, c, b).with_color(Color::RED)), &mut builder);
    let vertices = builder.render.geometry.vertices();
    for triangle in builder.render.geometry.indices().chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|i| vertices[triangle[i] as usize].pos);
        assert!((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) > 0.);
    }
}

#[test]
fn pointers_and_collections_draw_their_values() {
    let mut builder = ImmediateRenderBuilder::default();
    let rect = rect2i(0, 0, 1, 1);
    let one = vertices(&mut builder, rect).len();

    let mut array = [rect, rect];
    assert_eq!(vertices(&mut builder, &array[..]).len(), 2 * one);
    assert_eq!(vertices(&mut builder, &mut array[..]).len(), 2 * one);
    assert_eq!(vertices(&mut builder, &mut array).len(), 2 * one);
    assert_eq!(vertices(&mut builder, Box::new(rect)).len(), one);
    assert_eq!(vertices(&mut builder, std::rc::Rc::new(rect)).len(), one);
    assert_eq!(vertices(&mut builder, std::sync::Arc::<[_]>::from(array)).len(), 2 * one);
    assert_eq!(vertices(&mut builder, std::borrow::Cow::Borrowed(&array[..])).len(), 2 * one);

    let mut deque = std::collections::VecDeque::from(vec![rect, rect]);
    deque.push_front(rect);
    assert_eq!(vertices(&mut builder, &deque).len(), 3 * one);
    assert_eq!(vertices(&mut builder, std::collections::LinkedList::from(array)).len(), 2 * one);

    // Drawn in order: the last color is the current one.
    let colors = vertices(&mut builder, (std::collections::VecDeque::from([Color::BLUE, Color::RED]), rect));
    assert!(colors.iter().all(|(_, color)| *color == Color::RED), "{colors:?}");
}

#[test]
fn the_shader_is_a_stack_and_an_effect_its_parameters() {
    let mut builder = ImmediateRenderBuilder::default();
    let triangle = Triangle::<Vec2>::new(vec2(0., 0.), vec2(1., 0.), vec2(0., 1.));
    let invert = ColorShift { invert: 1., ..___() };

    Drawable::draw_in(&(triangle, DrawWith::new(invert, triangle), triangle), &mut builder);
    let params: Vec<_> = builder.render.draw_call.iter().map(|call| call.shader_params[1].x).collect();
    assert_eq!(params, [0., 1., 0.]);
    assert_eq!(builder.shader_state(), ShaderState::default());

    // Only the first value is left: nothing is popped.
    assert_eq!(builder.pop_shader(), None);
    builder.push_shader(Pixelate::new(4.));
    assert_eq!(builder.shader_params()[1], gvec4(0., 4., 4., 0.));
    assert!(builder.dup_shader());
    assert_eq!(builder.pop_shader(), Some(Pixelate::new(4.).shader_state()));
    assert_eq!(builder.pop_shader(), Some(Pixelate::new(4.).shader_state()));
    assert_eq!(builder.shader_state(), ShaderState::default());
}

#[test]
fn a_line_has_uv_along_and_across() {
    let mut builder = ImmediateRenderBuilder::default();
    builder.set_thickness(0.5);
    vertices(&mut builder, Segment2::new(vec2(1., 0.), vec2(4., 0.)));
    let uv: Vec<_> = builder.render.geometry.vertices().iter().map(|vertex| vertex.uv).collect();
    // From the start on the right side, then back on the left side.
    assert_eq!(uv.iter().map(|uv| uv[0]).collect::<Vec<_>>(), [UV::new(0., 1.), UV::new(1., 1.), UV::new(1., 0.), UV::new(0., 0.)]);
    assert_eq!(uv.iter().map(|uv| uv[1]).collect::<Vec<_>>(), [UV::new(0., -0.25), UV::new(3., -0.25), UV::new(3., 0.25), UV::new(0., 0.25)]);
}

#[test]
fn a_pow_warp_is_the_formula() {
    let center = vec2(1., 1.);
    let square = PowWarp::new(center, 2.);
    assert_eq!(square.transform_point(center + vec2(0.5, -2.)), center + vec2(0.25, -4.));
    assert_eq!(square.transform_point(center), center);
    // From the center: only the distance changes.
    let radial = square.with_kind(1.);
    assert_eq!(radial.transform_point(center + vec2(3., 4.)), center + vec2(15., 20.));
    // In between: the distance on each axis (3 and 4) and from the center (5), mixed.
    assert_eq!(square.transform_point(center + vec2(3., 4.)), center + vec2(9., 16.));
    assert_eq!(square.with_kind(0.5).transform_point(center + vec2(3., 4.)), center + vec2(12., 18.));
    // The points at the radius don't move.
    let wide = square.with_radius(2.);
    assert_eq!(wide.transform_point(center + vec2(2., -2.)), center + vec2(2., -2.));
    assert_eq!(wide.transform_point(center + vec2(1., 0.)), center + vec2(0.5, 0.));
    assert_eq!(PowWarp::default().transform_point(vec2(3., -7.)), vec2(3., -7.));
}

#[test]
fn a_transformed_drawable_is_cut_and_moved() {
    let mut builder = ImmediateRenderBuilder::default();
    builder.set_color(Color::RED);
    let triangle = Triangle::<Vec2>::new(vec2(0., 0.), vec2(2., 0.), vec2(0., 2.));

    // Not moved: the same triangle, cut in 16, with the same winding.
    let drawn = vertices(&mut builder, DrawTransformed::new(PowWarp::default(), triangle).with_subdivisions(4));
    assert_eq!(drawn.len(), 15);
    assert_eq!(builder.render.geometry.indices().len(), 16 * 3);
    assert!(drawn.iter().all(|(_, color)| *color == Color::RED));
    assert_near(bounds(&drawn), [0., 0., 2., 2.]);
    let positions = builder.render.geometry.vertices();
    for triangle in builder.render.geometry.indices().chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| positions[triangle[i] as usize].pos);
        let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        assert!(area > 0., "{triangle:?}");
    }

    // Squared from the origin: the middle of the long side goes from (1, 1) to (1, 1), a quarter of it from (1.5, 0.5) to (2.25, 0.25).
    let drawn = vertices(&mut builder, DrawTransformed::new(PowWarp::new(Vec2::ZERO, 2.), triangle).with_subdivisions(4));
    let has = |pos: Vec2| drawn.iter().any(|(drawn, _)| (*drawn - pos).length() < 1e-4);
    assert!(has(vec2(1., 1.)) && has(vec2(2.25, 0.25)) && has(vec2(4., 0.)));
}

#[test]
fn a_wireframe_hides_the_edges_inside_a_face() {
    // The number of triangles drawn, and of their hidden edges: a barycentric coordinate that is at least 1 on each corner.
    let wire = |drawable: &dyn Fn(&mut ImmediateRenderBuilder)| {
        let mut builder = ImmediateRenderBuilder::default();
        drawable(&mut builder);
        let vertices = builder.render.geometry.vertices();
        assert_eq!(builder.render.geometry.indices().len(), vertices.len());
        let hidden = vertices
            .chunks_exact(3)
            .map(|corners| {
                let coordinates = corners.iter().map(|vertex| [vertex.uv[3].x, vertex.uv[3].y, vertex.uv[2].x]).collect::<Vec<_>>();
                (0..3).filter(|&i| coordinates.iter().all(|coordinate| coordinate[i] >= 1.)).count()
            })
            .sum::<usize>();
        (vertices.len() / 3, hidden)
    };
    let square = rect2(0., 0., 2., 2.);
    // The diagonal of the square is hidden on its two triangles.
    assert_eq!(wire(&|builder| DrawWireframe::new(square).draw_in(builder)), (2, 2));
    assert_eq!(wire(&|builder| DrawWireframe::new(square).with_triangles(true).draw_in(builder)), (2, 0));

    // A face in 3D is drawn on both sides: the wireframe, seen from both sides, keeps each triangle once, its diagonal hidden.
    let face = Face::<Vec3> { points: [vec3(0., 0., 0.), vec3(1., 0., 0.), vec3(1., 1., 0.), vec3(0., 1., 0.)] };
    assert_eq!(wire(&|builder| DrawWireframe::new(face).draw_in(builder)), (2, 2));
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "the copy must be the same as the last value")]
fn push_dup_needs_the_last_value() {
    let mut builder: ImmediateRenderBuilder = ImmediateRenderBuilder::default();
    builder.push(Color::RED);
    builder.push_dup(Color::BLUE);
}

#[test]
fn a_nan_can_be_duplicated() {
    let mut builder: ImmediateRenderBuilder = ImmediateRenderBuilder::default();
    builder.push(LineThickness(float::NAN));
    assert!(Dup::<LineThickness<float>>::dup(&mut builder));
}

#[test]
fn a_line_has_the_current_thickness_or_its_own() {
    let mut builder = ImmediateRenderBuilder::default();
    let line = DrawLine::new(vec2(0., 0.), vec2(1., 0.));
    builder.set_thickness(0.5);
    assert_near(bounds(&vertices(&mut builder, line)), [0., -0.25, 1., 0.25]);
    let red = vertices(&mut builder, line.with_thickness(0.2).with_color(Color::RED));
    assert_near(bounds(&red), [0., -0.1, 1., 0.1]);
    assert!(red.iter().all(|(_, color)| *color == Color::RED));
    assert_eq!(builder.thickness(), 0.5);
}
