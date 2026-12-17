use super::*;

pub mod prelude {
    pub use super::{MAX_TEXTURES, UV, UVRect, Vertex, VertexIndex, traits::*};
}

pub mod traits {}

pub type VertexIndex = u32;

pub type Vertex2 = VertexOf<2>;
pub type Vertex3 = VertexOf<3>;
pub type Vertex = Vertex3;

pub type UV = GVector<2>;
pub type UVRect = GRect2;

/// The number of textures of a draw call, each one with its own [`UV`] in the vertices.
pub const MAX_TEXTURES: usize = 4;

#[repr(C)]
#[derive(Copy, Clone, Default, Debug, PartialEq, PartialOrd)]
pub struct VertexOf<const N: usize = 3> {
    pub pos: GVector<N>,
    pub color: GColor,
    /// The uv of each texture of the draw call.
    pub uv: [UV; MAX_TEXTURES],
}

pub trait WgpuVertexDesc {
    fn lib_wgpu_vertex_description() -> wgpu::VertexBufferLayout<'static>;
}
impl<const N: usize> WgpuVertexDesc for VertexOf<N>
where
    GVector<N>: WgpuVertex,
{
    fn lib_wgpu_vertex_description() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: std::mem::offset_of!(Self, pos) as wgpu::BufferAddress,
                    shader_location: 0,
                    format: GVector::<N>::VERTEX_FORMAT,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::offset_of!(Self, color) as wgpu::BufferAddress,
                    shader_location: 1,
                    format: GColor::VERTEX_FORMAT,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::offset_of!(Self, uv) + 0 * std::mem::size_of::<UV>()) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: UV::VERTEX_FORMAT,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::offset_of!(Self, uv) + 1 * std::mem::size_of::<UV>()) as wgpu::BufferAddress,
                    shader_location: 3,
                    format: UV::VERTEX_FORMAT,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::offset_of!(Self, uv) + 2 * std::mem::size_of::<UV>()) as wgpu::BufferAddress,
                    shader_location: 4,
                    format: UV::VERTEX_FORMAT,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::offset_of!(Self, uv) + 3 * std::mem::size_of::<UV>()) as wgpu::BufferAddress,
                    shader_location: 5,
                    format: UV::VERTEX_FORMAT,
                },
            ],
        }
    }
}

// + no padding
unsafe impl<const N: usize> BitAllUsed for VertexOf<N>
where
    GVector<N>: BitAllUsed,
    GColor: BitAllUsed,
    UV: BitAllUsed,
{
}
impl<const N: usize> VertexOf<N> {
    pub const fn new() -> Self {
        Self {
            pos: GVector::ZERO,
            color: GColor::WHITE,
            uv: [zero(); MAX_TEXTURES],
        }
    }
    pub const fn with_position(self, position: GVector<N>) -> Self {
        Self { pos: position, ..self }
    }
    pub const fn with_color(self, color: GColor) -> Self {
        Self { color, ..self }
    }
    /// The same uv for every texture.
    pub const fn with_uv(self, uv: UV) -> Self {
        Self { uv: [uv; MAX_TEXTURES], ..self }
    }
    /// The uv of one texture. Panics if `texture` isn't less than [`MAX_TEXTURES`].
    pub const fn with_uv_at(mut self, texture: usize, uv: UV) -> Self {
        self.uv[texture] = uv;
        self
    }
}
impl From<Vertex2> for Vertex3 {
    fn from(value: Vertex2) -> Self {
        Self {
            pos: value.pos.with_z(zero()),
            color: value.color,
            uv: value.uv,
        }
    }
}

/// Every field: the position, the color, and the uv of each texture.
impl<const N: usize> Lerp<Gfloat> for VertexOf<N>
where
    GVector<N>: Lerp<Gfloat, Output = GVector<N>>,
{
    type Output = Self;
    fn lerp_unclamped(self, dest: Self, coef: Gfloat) -> Self {
        Self {
            pos: self.pos.lerp_unclamped(dest.pos, coef),
            color: self.color.lerp_unclamped(dest.color, coef),
            uv: std::array::from_fn(|i| self.uv[i].lerp_unclamped(dest.uv[i], coef)),
        }
    }
}
