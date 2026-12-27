//! A drawer without any rendering api: it only records the geometry.
use super::*;
use hexga_core::collections::ScopePush;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FakeTexture(u32);
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FakeSampler;
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FakeShader(u32);
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FakeFont;
pub(crate) struct FakeMesh;

pub(crate) struct Recorder {
    pub(crate) vertices: Vec<Vertex>,
    /// The first texture of each geometry.
    textures: Vec<Option<FakeTexture>>,
    meshes: usize,
    matrix: Vec<Mat4>,
    color: Vec<Color>,
    mix: Vec<ColorMix>,
    thickness: Vec<LineThickness>,
    sampler: Vec<FakeSampler>,
    shader: Vec<FakeShader>,
    font: Vec<FakeFont>,
    viewport: Vec<Viewport>,
    scissor: Vec<Scissor>,
}
impl Default for Recorder {
    fn default() -> Self {
        Self {
            vertices: vec![],
            textures: vec![],
            meshes: 0,
            matrix: vec![Mat4::IDENTITY],
            color: vec![Color::WHITE],
            mix: vec![ColorMix::IDENTITY],
            thickness: vec![LineThickness::initial()],
            sampler: vec![FakeSampler],
            shader: vec![FakeShader(0)],
            font: vec![FakeFont],
            viewport: vec![Viewport::default()],
            scissor: vec![Scissor::default()],
        }
    }
}

impl Recorder {
    /// With the identity matrix.
    pub(crate) fn pixels_per_unit(pixels: float) -> Self {
        Self { viewport: vec![Viewport { rect: Rect2::new(Vec2::ZERO, Vec2::splat(pixels * 2.)), ..Viewport::default() }], ..Self::default() }
    }
}

macro_rules! impl_stack {
    ($($field:ident: $value:ty),*) => {
        $(
            impl Push<$value> for Recorder {
                type Output = ();
                fn push(&mut self, value: $value) {
                    self.$field.push(value);
                }
            }
            impl Pop<$value> for Recorder {
                fn pop(&mut self) -> Option<$value> {
                    if self.$field.len() > 1 { self.$field.pop() } else { None }
                }
            }
            impl Dup<$value> for Recorder {
                fn dup(&mut self) -> bool {
                    let value = self.$field.last().unwrap().clone();
                    self.$field.push(value);
                    true
                }
            }
            impl DrawStack<$value> for Recorder {
                fn update_current<F: FnOnce(&$value) -> $value>(&mut self, f: F) -> $value {
                    let current = self.$field.last_mut().unwrap();
                    let value = f(current);
                    std::mem::replace(current, value)
                }
            }
        )*
    };
}
impl_stack!(matrix: Mat4, color: Color, mix: ColorMix, thickness: LineThickness, sampler: FakeSampler, shader: FakeShader, font: FakeFont, viewport: Viewport, scissor: Scissor);

impl<T: Clone> ScopeWith<T> for Recorder
where
    Self: Push<T> + Pop<T>,
{
    type Scope<'a> = ScopePush<&'a mut Self, Self, T>;
    fn scope_with(&mut self, value: &T) -> Self::Scope<'_> {
        ScopePush::new(self, value.clone())
    }
}
impl GetMatrix for Recorder {
    fn matrix(&self) -> Mat4 {
        *self.matrix.last().unwrap()
    }
}
impl SetMatrix for Recorder {
    fn set_matrix(&mut self, matrix: Mat4) -> &mut Self {
        self.update_current(|_| matrix);
        self
    }
}
impl GetColorMix for Recorder {
    fn color_mix(&self) -> ColorMix {
        *self.mix.last().unwrap()
    }
}
impl SetColorMix for Recorder {
    fn set_color_mix(&mut self, mix: ColorMix) -> &mut Self {
        self.update_current(|_| mix);
        self
    }
}
impl GetDrawColor for Recorder {
    fn color(&self) -> Color {
        *self.color.last().unwrap()
    }
}
impl SetDrawColor for Recorder {
    fn set_color(&mut self, color: Color) -> &mut Self {
        self.update_current(|_| color);
        self
    }
}
impl GetLineThickness for Recorder {
    fn thickness(&self) -> float {
        self.thickness.last().unwrap().0
    }
}
impl SetLineThickness for Recorder {
    fn set_thickness(&mut self, thickness: float) -> &mut Self {
        self.update_current(|_| LineThickness(thickness));
        self
    }
}
impl GetViewport for Recorder {
    fn viewport(&self) -> Viewport {
        *self.viewport.last().unwrap()
    }
}
impl SetViewport for Recorder {
    fn set_viewport(&mut self, viewport: Viewport) -> &mut Self {
        self.update_current(|_| viewport);
        self
    }
}
impl GetScissor for Recorder {
    fn scissor(&self) -> Scissor {
        *self.scissor.last().unwrap()
    }
}
impl SetScissor for Recorder {
    fn set_scissor(&mut self, scissor: Scissor) -> &mut Self {
        self.update_current(|_| scissor);
        self
    }
}
impl GetUiResolution for Recorder {
    fn ui_resolution(&self) -> UiResolution {
        UiResolution::from_viewport(self.viewport().rect.size, &self.matrix())
    }
}
impl MeshExtend for Recorder {
    fn extend_indexed(&mut self, vertex: impl IntoIterator<Item = Vertex>, _index: impl IntoIterator<Item = VertexIndex>) {
        self.vertices.extend(vertex);
    }
    fn geometry_indexed(&mut self, vertex: &[Vertex], _index: &[VertexIndex]) {
        self.vertices.extend(vertex);
    }
}
impl TexturedMeshExtend for Recorder {
    type Texture = FakeTexture;
    fn extend_indexed_with_textures(&mut self, textures: [Option<&FakeTexture>; MAX_TEXTURES], vertex: impl IntoIterator<Item = Vertex>, index: impl IntoIterator<Item = VertexIndex>) {
        self.textures.push(textures[0].copied());
        self.extend_indexed(vertex, index);
    }
}
impl DrawerState for Recorder {
    type Sampler = FakeSampler;
    type Shader = FakeShader;
    type Mesh = FakeMesh;
    type Font = FakeFont;
}
impl Drawer for Recorder {
    fn draw_mesh(&mut self, _mesh: FakeMesh) -> &mut Self {
        self.meshes += 1;
        self
    }
}

// What a rendering api implements for its own types.
impl IntoDrawTexture for FakeTexture {
    type Texture = Self;
    fn into_draw_texture(self) -> DrawTexture<Self> {
        DrawTexture::whole(self)
    }
}
impl<D: Drawer<Texture = FakeTexture>> Drawable<D> for FakeTexture {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        rect2(0., 0., 1., 1.).with_texture(*self).draw_in(drawer);
    }
}
impl<D: Drawer<Mesh = FakeMesh>> Drawable<D> for FakeMesh {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        drawer.draw_mesh(FakeMesh);
    }
}
impl StackState for FakeShader {
    type Value = Self;
    fn stack_value(&self) -> Self {
        self.clone()
    }
}

#[test]
fn a_drawer_without_rendering_api_draws_the_shapes_and_its_own_types() {
    let mut drawer = Recorder::default();
    let rect = rect2(0., 0., 2., 1.);
    (Color::RED, rect, FakeTexture(7), DrawWith::new(Color::BLUE, rect), FakeMesh).draw_in(&mut drawer);
    assert_eq!(drawer.textures, [None, Some(FakeTexture(7)), None]);
    assert_eq!(drawer.meshes, 1);
    let colors: Vec<_> = drawer.vertices.iter().step_by(4).map(|vertex| vertex.color).collect();
    assert_eq!(colors, [GColor::RED, GColor::RED, GColor::BLUE]);
    assert_eq!(drawer.color(), Color::RED);
}

#[test]
fn its_own_states_have_the_same_stacks() {
    let mut drawer = Recorder::default();
    DrawPush((FakeShader(1), LineThickness(0.5))).draw_in(&mut drawer);
    assert_eq!((drawer.shader.last(), drawer.thickness()), (Some(&FakeShader(1)), 0.5));
    DrawPop::<(FakeShader, LineThickness)>::new().draw_in(&mut drawer);
    assert_eq!((drawer.shader.last(), drawer.thickness()), (Some(&FakeShader(0)), LineThickness::<float>::initial().0));

    // A mix is added to the current one with `DrawWith`, then restored.
    let fade = ColorMix::opacity(0.5);
    DrawWith::new(fade, DrawWith::new(fade, rect2(0., 0., 1., 1.))).draw_in(&mut drawer);
    assert!(drawer.vertices.iter().all(|vertex| vertex.color.a == 0.25));
    assert_eq!(drawer.color_mix(), ColorMix::IDENTITY);
}

#[test]
fn the_drawables_of_a_drawer_can_be_boxed() {
    let drawables: Vec<Box<dyn Drawable<Recorder, Output = ()>>> = vec![Box::new(rect2(0., 0., 1., 1.)), Box::new(FakeTexture(1)), Box::new(Segment2::new(vec2(0., 0.), vec2(1., 0.)))];
    let mut drawer = Recorder::default();
    drawables.draw_in(&mut drawer);
    assert_eq!(drawer.textures, [None, Some(FakeTexture(1)), None]);
}

#[test]
fn the_precision_and_the_dimension_can_be_chosen() {
    let mut drawer = Recorder::default();
    let corner = |x, y, z| Vector3::<f64>::new(x, y, z);
    let triangle: DrawTriangle<f64, 3> = DrawTriangle::new(corner(0., 0., 1.), corner(1., 0., 2.), corner(0., 1., 3.));
    DrawWith::new(Color::RED, triangle).draw_in(&mut drawer);
    drawer.fill_triangle(DrawTriangle::new(vec2(0., 0.), vec2(1., 0.), vec2(0., 1.)));
    let depths: Vec<_> = drawer.vertices.iter().map(|vertex| vertex.pos.z).collect();
    assert_eq!(depths, [1., 2., 3., 0., 0., 0.]);

    // The thickness has the precision of the shape.
    let thickness: f64 = 0.5;
    DrawOutline::new(Circle::new(Vector2::<f64>::new(0., 0.), 1.)).with_thickness(thickness).draw_in(&mut drawer);
    DrawOutline::new(Circle::new(Vector2::<i32>::new(0, 0), 1)).draw_in(&mut drawer);
}

#[test]
fn any_drawer_has_a_viewport_and_a_scissor() {
    /// Draws its content on the left half of the viewport, cut by a scissor.
    struct LeftHalf<T>(T);
    impl<D: Drawer, T: Drawable<D>> Drawable<D> for LeftHalf<T> {
        type Output = ();
        fn draw_in(&self, drawer: &mut D) {
            let left = drawer.viewport().split_x(2.).next().unwrap();
            DrawWith::new((left, rect2i(1, 2, 3, 4)), &self.0).draw_in(drawer);
        }
    }
    struct Check;
    impl Drawable<Recorder> for Check {
        type Output = ();
        fn draw_in(&self, drawer: &mut Recorder) {
            assert_eq!(drawer.viewport().rect, rect2(0., 0., 400., 600.));
            assert_eq!(drawer.scissor(), rect2i(1, 2, 3, 4));
            drawer.meshes += 1;
        }
    }
    let mut drawer = Recorder::default();
    let whole = Viewport { rect: rect2(0., 0., 800., 600.), ..Default::default() };
    drawer.set_viewport(whole);
    LeftHalf(Check).draw_in(&mut drawer);
    assert_eq!(drawer.meshes, 1);
    assert_eq!((drawer.viewport(), drawer.scissor()), (whole, Scissor::default()));
}
