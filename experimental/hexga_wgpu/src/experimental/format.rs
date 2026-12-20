use super::*;
use hexga_draw::{GColor, GVector, MAX_TEXTURES, UV, VertexOf};

pub type WgpuVertexFormat = wgpu::VertexFormat;
pub type WgpuIndexFormat = wgpu::IndexFormat;

pub trait WgpuIndex {
    const INDEX_FORMAT: WgpuIndexFormat;
}
impl WgpuIndex for u16 {
    const INDEX_FORMAT: WgpuIndexFormat = WgpuIndexFormat::Uint16;
}
impl WgpuIndex for u32 {
    const INDEX_FORMAT: WgpuIndexFormat = WgpuIndexFormat::Uint32;
}

pub trait WgpuVertex {
    const VERTEX_FORMAT: WgpuVertexFormat;
}

impl WgpuVertex for u8 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint8;
}
impl WgpuVertex for u16 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint16;
}
impl WgpuVertex for u32 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint32;
}

impl WgpuVertex for i8 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint8;
}
impl WgpuVertex for i16 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint16;
}
impl WgpuVertex for i32 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint32;
}

impl WgpuVertex for f32 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float32;
}
impl WgpuVertex for f64 {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float64;
}

impl WgpuVertex for [u8; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint8;
}
impl WgpuVertex for [u8; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint8x2;
}
impl WgpuVertex for [u8; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint8x4;
}

impl WgpuVertex for [u16; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint16;
}
impl WgpuVertex for [u16; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint16x2;
}
impl WgpuVertex for [u16; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint16x4;
}

impl WgpuVertex for [u32; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint32;
}
impl WgpuVertex for [u32; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint32x2;
}
impl WgpuVertex for [u32; 3] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint32x3;
}
impl WgpuVertex for [u32; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Uint32x4;
}

impl WgpuVertex for [i8; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint8;
}
impl WgpuVertex for [i8; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint8x2;
}
impl WgpuVertex for [i8; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint8x4;
}

impl WgpuVertex for [i16; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint16;
}
impl WgpuVertex for [i16; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint16x2;
}
impl WgpuVertex for [i16; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint16x4;
}

impl WgpuVertex for [i32; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint32;
}
impl WgpuVertex for [i32; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint32x2;
}
impl WgpuVertex for [i32; 3] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint32x3;
}
impl WgpuVertex for [i32; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Sint32x4;
}

impl WgpuVertex for [f32; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float32;
}
impl WgpuVertex for [f32; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float32x2;
}
impl WgpuVertex for [f32; 3] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float32x3;
}
impl WgpuVertex for [f32; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float32x4;
}

impl WgpuVertex for [f64; 1] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float64;
}
impl WgpuVertex for [f64; 2] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float64x2;
}
impl WgpuVertex for [f64; 3] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float64x3;
}
impl WgpuVertex for [f64; 4] {
    const VERTEX_FORMAT: wgpu::VertexFormat = wgpu::VertexFormat::Float64x4;
}

impl<T, const N: usize> WgpuVertex for Vector<T, N>
where
    [T; N]: WgpuVertex,
{
    const VERTEX_FORMAT: WgpuVertexFormat = <[T; N]>::VERTEX_FORMAT;
}
impl<T> WgpuVertex for Rgba<T>
where
    [T; 4]: WgpuVertex,
{
    const VERTEX_FORMAT: WgpuVertexFormat = <[T; 4]>::VERTEX_FORMAT;
}
impl<T> WgpuVertex for HslaOf<T>
where
    [T; 4]: WgpuVertex,
{
    const VERTEX_FORMAT: WgpuVertexFormat = <[T; 4]>::VERTEX_FORMAT;
}

impl<T> WgpuVertex for TimeOf<T>
where
    T: WgpuVertex,
{
    const VERTEX_FORMAT: WgpuVertexFormat = <T>::VERTEX_FORMAT;
}
impl<T> WgpuVertex for AngleOf<T>
where
    T: WgpuVertex,
{
    const VERTEX_FORMAT: WgpuVertexFormat = <T>::VERTEX_FORMAT;
}

/// The layout of a whole vertex, made of several [`WgpuVertex`].
pub trait WgpuVertexDesc {
    fn lib_wgpu_vertex_description() -> wgpu::VertexBufferLayout<'static>;
}
/// The position, the color, then one uv for each texture, in this order.
impl<const N: usize> WgpuVertexDesc for VertexOf<N>
where
    GVector<N>: WgpuVertex,
{
    fn lib_wgpu_vertex_description() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &const {
                let pos = wgpu::VertexAttribute {
                    offset: std::mem::offset_of!(Self, pos) as wgpu::BufferAddress,
                    shader_location: 0,
                    format: GVector::<N>::VERTEX_FORMAT,
                };
                let mut attributes = [pos; 2 + MAX_TEXTURES];
                attributes[1] = wgpu::VertexAttribute {
                    offset: std::mem::offset_of!(Self, color) as wgpu::BufferAddress,
                    shader_location: 1,
                    format: GColor::VERTEX_FORMAT,
                };
                let mut i = 0;
                while i < MAX_TEXTURES {
                    attributes[2 + i] = wgpu::VertexAttribute {
                        offset: (std::mem::offset_of!(Self, uv) + i * std::mem::size_of::<UV>()) as wgpu::BufferAddress,
                        shader_location: 2 + i as u32,
                        format: UV::VERTEX_FORMAT,
                    };
                    i += 1;
                }
                attributes
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attributes_of_a_vertex_follow_each_other() {
        let layout = VertexOf::<3>::lib_wgpu_vertex_description();
        let attributes: Vec<_> = layout.attributes.iter().map(|attribute| (attribute.shader_location, attribute.offset, attribute.format)).collect();
        use wgpu::VertexFormat::{Float32x2, Float32x3, Float32x4};
        assert_eq!(attributes, [(0, 0, Float32x3), (1, 12, Float32x4), (2, 28, Float32x2), (3, 36, Float32x2), (4, 44, Float32x2), (5, 52, Float32x2)]);
        assert_eq!(layout.array_stride, 60);
    }
}
