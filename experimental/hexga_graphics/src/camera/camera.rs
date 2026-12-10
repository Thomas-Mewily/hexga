use super::*;

// Based on https://docs.rs/macroquad/latest/macroquad/camera/index.html
pub trait GetCamera<F = float>: GetMatrix<F, 4, 4>
where
    F: Float,
{
    fn have_depth(&self) -> bool;
    //fn viewport(&self) -> Option<Rect2i>;

    fn camera(&self) -> Camera<F> {
        Camera {
            matrix: self.matrix(),
            depth: self.have_depth(),
        }
    }

    /*
    fn push(&self) where Camera : CastFrom<Camera<F>>, Self:Sized
    {
        Cam.push_cam(self);
    }
    fn pop(&self) where Camera : CastFrom<Camera<F>>, Self:Sized
    {
        Cam.pop_cam();
    }
    fn scope<S>(&self, scope:S) where S: FnOnce(), Camera : CastFrom<Camera<F>>, Self:Sized
    {
        Cam.scope_cam(self, scope);
    }*/
}
pub trait SetCamera<F = float>: SetMatrix<F, 4, 4> {
    fn set_camera(&mut self, camera: Camera<F>) -> &mut Self;
}

pub type Camera3D = Camera3DOf<float>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera3DOf<F>
where
    F: Float,
{
    pub pos: Vector3<F>,
    pub target: Vector3<F>,
    pub up: Vector3<F>,
    pub perspective: CameraPerspective<F>,
    pub viewport: Option<Rect2i>,
}

/*
impl<F> Default for Camera3DOf<F> where F:Float
{
    fn default() -> Self {
        Self { position: Vector3::ZERO.with_z(one()), target: zero(), up: Vector3::Y, perspective: ___(), viewport: None }
    }
}
*/
impl<F> GetMatrix<F, 4, 4> for Camera3DOf<F>
where
    F: Float,
{
    fn matrix(&self) -> Matrix<F, 4, 4> {
        self.matrix()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CameraPerspective<F = float>
where
    F: Float,
{
    pub aspect: F,
    pub y_fov: AngleOf<F>,
    pub z_near: F,
    pub z_far: F,
}
/*
impl<F> Default for CameraPerspective<F> where F:Float
{
    fn default() -> Self
    {
        Self { aspect: (16. / 9.).cast_into(), fovy: AngleOf::from_degree(F::cast_from(45.)), znear: F::cast_from(0.1), zfar: F::cast_from(100.0) }
    }
}*/
impl<F> From<CameraPerspective<F>> for Matrix4<F>
where
    F: Float,
{
    // Based on https://docs.rs/cgmath/latest/src/cgmath/projection.rs.html#108
    fn from(p: CameraPerspective<F>) -> Self {
        debug_assert!(p.y_fov > AngleOf::ZERO && p.y_fov < AngleOf::HALF);
        debug_assert!(p.aspect != F::ZERO);
        debug_assert!(p.z_near > F::ZERO && p.z_far > F::ZERO && p.z_far != p.z_near);

        let two = F::TWO;
        let f = (p.y_fov / two).cot();

        let m00 = f / p.aspect;
        let m11 = f;
        let m22 = (p.z_far + p.z_near) / (p.z_near - p.z_far);
        let m23 = -F::ONE;
        let m32 = (two * p.z_far * p.z_near) / (p.z_near - p.z_far);

        Matrix4::from_col(Vector4::new(
            Vector4::new(m00, F::ZERO, F::ZERO, F::ZERO),
            Vector4::new(F::ZERO, m11, F::ZERO, F::ZERO),
            Vector4::new(F::ZERO, F::ZERO, m22, m23),
            Vector4::new(F::ZERO, F::ZERO, m32, F::ZERO),
        ))
    }
}

/*
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection
{
    Perspective,
    Orthographics,
}*/

impl<F> Camera3DOf<F>
where
    F: Float,
{
    fn matrix(&self) -> Matrix4<F> {
        // https://sotrh.github.io/learn-wgpu/beginner/tutorial6-uniforms/#a-perspective-camera
        let view: Matrix<F, 4, 4> = Matrix4::<F>::look_at_rh(self.pos, self.target, self.up);
        let proj = Matrix4::<F>::from(self.perspective);
        Self::OPENGL_TO_WGPU_MATRIX * proj * view
    }

    pub(crate) const OPENGL_TO_WGPU_MATRIX: Matrix4<F> = Matrix4::from_col(vector4(
        vector4(F::ONE, F::ZERO, F::ZERO, F::ZERO),
        vector4(F::ZERO, F::ONE, F::ZERO, F::ZERO),
        vector4(F::ZERO, F::ZERO, F::HALF, F::ZERO),
        vector4(F::ZERO, F::ZERO, F::HALF, F::ONE),
    ));
}

impl<F> GetCamera<F> for Camera3DOf<F>
where
    F: Float,
{
    fn have_depth(&self) -> bool {
        true
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Camera<F = float> {
    pub matrix: Matrix4<F>,
    /// Camera metadata. The engine's shared pipeline always tests and writes depth;
    /// this flag does not disable depth testing or change pipeline state.
    pub depth: bool,
}
impl<F> Debug for Camera<F>
where
    F: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Camera").field("matrix", &self.matrix).field("depth", &self.depth).finish()
    }
}
impl<T> Map for Camera<T> {
    type Item = T;
    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(T) -> T,
    {
        Camera {
            matrix: self.matrix.map(f),
            depth: self.depth,
        }
    }
}
impl<T> MapInto for Camera<T> {
    type Item = T;
    type WithType<R> = Camera<R>;
    fn map_into<F, R>(self, f: F) -> Self::WithType<R>
    where
        F: FnMut(T) -> R,
    {
        Camera {
            matrix: self.matrix.map_into(f),
            depth: self.depth,
        }
    }
}

// A camera is too small to be worth many threads: the regular maps.
impl<T> ParMap for Camera<T> {}
impl<T> ParMapInto for Camera<T> {}

impl<F> GetPosition<F, 3> for Camera<F>
where
    F: Float,
{
    fn pos(&self) -> Vector<F, 3> {
        self.matrix.pos()
    }
}
impl<F> SetPosition<F, 3> for Camera<F>
where
    F: Float,
{
    fn set_pos(&mut self, pos: Vector<F, 3>) -> bool {
        self.matrix.set_pos(pos)
    }
}
impl<F> GetScale<F, 3> for Camera<F>
where
    F: Float,
{
    fn scale(&self) -> Vector<F, 3> {
        self.matrix.scale()
    }
}
impl<F> SetScale<F, 3> for Camera<F>
where
    F: Float,
{
    fn set_scale(&mut self, scale: Vector<F, 3>) -> &mut Self {
        self.matrix.set_scale(scale);
        self
    }
}
impl<F> RotateX<F> for Camera<F>
where
    F: Float,
{
    fn rotate_x(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.matrix.rotate_x(angle);
        self
    }
}
impl<F> RotateY<F> for Camera<F>
where
    F: Float,
{
    fn rotate_y(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.matrix.rotate_y(angle);
        self
    }
}
impl<F> RotateZ<F> for Camera<F>
where
    F: Float,
{
    fn rotate_z(&mut self, angle: AngleOf<F>) -> &mut Self {
        self.matrix.rotate_z(angle);
        self
    }
}
impl<F> GetMatrix<F, 4, 4> for Camera<F>
where
    F: Float,
{
    fn matrix(&self) -> Matrix<F, 4, 4> {
        self.matrix
    }
}
impl<F> SetMatrix<F, 4, 4> for Camera<F>
where
    F: Float,
{
    fn set_matrix(&mut self, matrix: Matrix<F, 4, 4>) -> &mut Self {
        self.matrix = matrix;
        self
    }
}

impl<F> Camera<F>
where
    F: Float,
{
    pub const CAMERA_2D: Self = Self {
        matrix: Matrix4::IDENTITY,
        depth: false,
    };
    pub const CAMERA_3D: Self = Self {
        matrix: Matrix4::IDENTITY,
        depth: true,
    };

    pub fn new() -> Self {
        Self::___()
    }

    pub fn with_matrix(self, matrix: Matrix4<F>) -> Self {
        Self { matrix, ..self }
    }
    pub fn with_depth(self, depth: bool) -> Self {
        Self { depth, ..self }
    }
}
impl<F> Default for Camera<F>
where
    F: Float,
{
    fn default() -> Self {
        Self::CAMERA_3D
    }
}
impl<F> GetCamera<F> for Camera<F>
where
    F: Float,
{
    fn have_depth(&self) -> bool {
        self.depth
    }
}
