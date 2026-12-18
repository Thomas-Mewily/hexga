use super::*;

#[allow(non_camel_case_types)]
/// Gpu Float
pub type Gfloat = f32;

/// Default floating-point type for GPU shader parameters.
pub type GpuFloat = Gfloat;

pub type GVector<const N: usize> = Vector<Gfloat, N>;
pub type GVec1 = Vector1<Gfloat>;
pub type GVec2 = Vector2<Gfloat>;
pub type GVec3 = Vector3<Gfloat>;
pub type GVec4 = Vector4<Gfloat>;

/// Inputs passed to a fragment shader, also usable when evaluating it on the CPU.
#[derive(Clone, Copy, Debug)]
pub struct Fragment {
    pub clip_position: GVec4,
    pub color: GVec4,
    pub uv0: GVec2,
    pub uv1: GVec2,
    pub uv2: GVec2,
    pub uv3: GVec2,
    pub time: Gfloat,
}

impl Fragment {
    pub fn new(uv0: GVec2, color: GVec4, time: Gfloat) -> Self {
        Self {
            clip_position: GVec4::ZERO,
            color,
            uv0,
            uv1: GVec2::ZERO,
            uv2: GVec2::ZERO,
            uv3: GVec2::ZERO,
            time,
        }
    }
}

pub const fn gvec1(x: Gfloat) -> GVec1 {
    GVec1::new(x)
}
pub const fn gvec2(x: Gfloat, y: Gfloat) -> GVec2 {
    GVec2::new(x, y)
}
pub const fn gvec3(x: Gfloat, y: Gfloat, z: Gfloat) -> GVec3 {
    GVec3::new(x, y, z)
}
pub const fn gvec4(x: Gfloat, y: Gfloat, z: Gfloat, w: Gfloat) -> GVec4 {
    GVec4::new(x, y, z, w)
}

pub type GRectangle<const N: usize> = RectOf<Gfloat, N>;
pub type GRect1 = GRectangle<1>;
pub type GRect2 = GRectangle<2>;
pub type GRect3 = GRectangle<3>;
pub type GRect4 = GRectangle<4>;

pub type GColor = GRgba;
pub type GRgba = Rgba<Gfloat>;
pub type GHsla = HslaOf<Gfloat>;

pub type GMatrix<const ROW: usize, const COL: usize> = Matrix<Gfloat, ROW, COL>;
pub type GSquareMatrix<const N: usize> = GMatrix<N, N>;
pub type GMat1 = GSquareMatrix<1>;
pub type GMat2 = GSquareMatrix<2>;
pub type GMat3 = GSquareMatrix<3>;
pub type GMat4 = GSquareMatrix<4>;
