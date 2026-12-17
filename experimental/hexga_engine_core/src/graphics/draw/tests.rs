use super::*;

/// The position and the color of the vertices drawn by `drawable`.
fn vertices(builder: &mut ImmediateRenderBuilder, drawable: impl Drawable) -> Vec<(Vec2, Color)> {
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
    Drawable::draw_in(&(Triangle::<Vec2>::new(a, b, c), DrawTriangle::new(a, c, b, Color::RED)), &mut builder);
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
