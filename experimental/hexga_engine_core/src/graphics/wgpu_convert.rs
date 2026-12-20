//! From the types of hexga to the ones of wgpu.
use super::*;

/// Similar to [`Into::into`], but we can't use it because both types are declared in other crates.
pub(crate) trait ExternLibConvert<Output> {
    fn convert(self) -> Output;
}

impl<T> ExternLibConvert<wgpu::Color> for T
where
    T: IColor,
    f64: CastRangeFrom<<T as IColor>::Component>,
{
    fn convert(self) -> wgpu::Color {
        let Rgba { r, g, b, a } = IColor::to_rgba_of::<f64>(self);
        wgpu::Color { r, g, b, a }
    }
}

/// `None` for [`BlendMode::OPAQUE`]: the same result without blending, which is faster and works with every format.
impl ExternLibConvert<Option<wgpu::BlendState>> for BlendMode {
    fn convert(self) -> Option<wgpu::BlendState> {
        (self != Self::OPAQUE).then(|| wgpu::BlendState { color: self.color.convert(), alpha: self.alpha.convert() })
    }
}
impl ExternLibConvert<wgpu::BlendComponent> for BlendComponent {
    fn convert(self) -> wgpu::BlendComponent {
        let (src_factor, dst_factor) = match self.operation {
            // WebGPU refuses any other factor than one for them, and they don't use it.
            BlendOperation::Min | BlendOperation::Max => (BlendFactor::One, BlendFactor::One),
            BlendOperation::Add | BlendOperation::Subtract | BlendOperation::ReverseSubtract => (self.src_factor, self.dst_factor),
        };
        wgpu::BlendComponent { src_factor: src_factor.convert(), dst_factor: dst_factor.convert(), operation: self.operation.convert() }
    }
}
impl ExternLibConvert<wgpu::BlendFactor> for BlendFactor {
    fn convert(self) -> wgpu::BlendFactor {
        match self {
            Self::Zero => wgpu::BlendFactor::Zero,
            Self::One => wgpu::BlendFactor::One,
            Self::Src => wgpu::BlendFactor::Src,
            Self::OneMinusSrc => wgpu::BlendFactor::OneMinusSrc,
            Self::SrcAlpha => wgpu::BlendFactor::SrcAlpha,
            Self::OneMinusSrcAlpha => wgpu::BlendFactor::OneMinusSrcAlpha,
            Self::Dst => wgpu::BlendFactor::Dst,
            Self::OneMinusDst => wgpu::BlendFactor::OneMinusDst,
            Self::DstAlpha => wgpu::BlendFactor::DstAlpha,
            Self::OneMinusDstAlpha => wgpu::BlendFactor::OneMinusDstAlpha,
            Self::SrcAlphaSaturated => wgpu::BlendFactor::SrcAlphaSaturated,
        }
    }
}
impl ExternLibConvert<wgpu::BlendOperation> for BlendOperation {
    fn convert(self) -> wgpu::BlendOperation {
        match self {
            Self::Add => wgpu::BlendOperation::Add,
            Self::Subtract => wgpu::BlendOperation::Subtract,
            Self::ReverseSubtract => wgpu::BlendOperation::ReverseSubtract,
            Self::Min => wgpu::BlendOperation::Min,
            Self::Max => wgpu::BlendOperation::Max,
        }
    }
}

impl ExternLibConvert<wgpu::CompareFunction> for DepthTest {
    fn convert(self) -> wgpu::CompareFunction {
        match self {
            Self::Disabled | Self::Always => wgpu::CompareFunction::Always,
            Self::Never => wgpu::CompareFunction::Never,
            Self::Less => wgpu::CompareFunction::Less,
            Self::Equal => wgpu::CompareFunction::Equal,
            Self::LessEqual => wgpu::CompareFunction::LessEqual,
            Self::Greater => wgpu::CompareFunction::Greater,
            Self::NotEqual => wgpu::CompareFunction::NotEqual,
            Self::GreaterEqual => wgpu::CompareFunction::GreaterEqual,
        }
    }
}
impl ExternLibConvert<Option<wgpu::Face>> for CullMode {
    fn convert(self) -> Option<wgpu::Face> {
        match self {
            Self::None => None,
            Self::Front => Some(wgpu::Face::Front),
            Self::Back => Some(wgpu::Face::Back),
        }
    }
}
