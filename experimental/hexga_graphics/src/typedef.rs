use super::*;

pub use hexga_draw::typedef::*;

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
