use super::*;

/// How a drawn color (the source) combines with the one already in the target (the destination).
///
/// Each component is `operation(source * src_factor, destination * dst_factor)`, with one equation for the red, the green and
/// the blue, and one for the alpha. The colors are not premultiplied by their alpha.
///
/// ```ignore
/// let _glow = Draw.scope_blend_mode(BlendMode::ADDITIVE);
/// // Keeps the darkest of both colors.
/// let darkest = BlendMode::ALPHA.with_color(BlendComponent::new(BlendFactor::One, BlendFactor::One, BlendOperation::Min));
/// Draw.quad().rect(rect).with(darkest);
/// ```
///
/// The same model as the one of wgpu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BlendMode {
    /// The equation of the red, the green and the blue.
    pub color: BlendComponent,
    /// The equation of the alpha.
    pub alpha: BlendComponent,
}
/// [`Self::ALPHA`]
impl Default for BlendMode {
    fn default() -> Self {
        Self::ALPHA
    }
}
impl BlendMode {
    /// Replaces the destination, alpha included: nothing is blended.
    pub const OPAQUE: Self = Self::new(BlendComponent::REPLACE, BlendComponent::REPLACE);
    /// The usual transparency.
    pub const ALPHA: Self = Self::new(
        BlendComponent::new(BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha, BlendOperation::Add),
        BlendComponent::OVER,
    );
    /// The usual transparency, for a source already multiplied by its alpha.
    pub const PREMULTIPLIED_ALPHA: Self = Self::new(BlendComponent::OVER, BlendComponent::OVER);
    /// Adds the light of the source: for a glow, a fire...
    pub const ADDITIVE: Self = Self::new(
        BlendComponent::new(BlendFactor::SrcAlpha, BlendFactor::One, BlendOperation::Add),
        BlendComponent::new(BlendFactor::One, BlendFactor::One, BlendOperation::Add),
    );

    pub const fn new(color: BlendComponent, alpha: BlendComponent) -> Self {
        Self { color, alpha }
    }
    /// Replaces the equation of the red, the green and the blue.
    pub const fn with_color(self, color: BlendComponent) -> Self {
        Self { color, ..self }
    }
    /// Replaces the equation of the alpha.
    pub const fn with_alpha(self, alpha: BlendComponent) -> Self {
        Self { alpha, ..self }
    }
}

/// One equation of a [`BlendMode`]: `operation(source * src_factor, destination * dst_factor)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BlendComponent {
    /// Multiplies the source: what the fragment shader returns.
    pub src_factor: BlendFactor,
    /// Multiplies the destination: what is in the target.
    pub dst_factor: BlendFactor,
    /// Combines both, once multiplied.
    pub operation: BlendOperation,
}
/// [`Self::REPLACE`]
impl Default for BlendComponent {
    fn default() -> Self {
        Self::REPLACE
    }
}
impl BlendComponent {
    /// The source.
    pub const REPLACE: Self = Self::new(BlendFactor::One, BlendFactor::Zero, BlendOperation::Add);
    /// `source + destination * (1 - source alpha)`
    pub const OVER: Self = Self::new(BlendFactor::One, BlendFactor::OneMinusSrcAlpha, BlendOperation::Add);

    pub const fn new(src_factor: BlendFactor, dst_factor: BlendFactor, operation: BlendOperation) -> Self {
        Self { src_factor, dst_factor, operation }
    }
}

/// What the source or the destination is multiplied by, in a [`BlendComponent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum BlendFactor {
    /// `0`
    Zero,
    /// `1`
    One,
    /// The same component of the source.
    Src,
    /// `1 - source`
    OneMinusSrc,
    /// The alpha of the source.
    SrcAlpha,
    /// `1 - source alpha`
    OneMinusSrcAlpha,
    /// The same component of the destination.
    Dst,
    /// `1 - destination`
    OneMinusDst,
    /// The alpha of the destination.
    DstAlpha,
    /// `1 - destination alpha`
    OneMinusDstAlpha,
    /// `min(source alpha, 1 - destination alpha)`
    SrcAlphaSaturated,
}

/// How the source and the destination are combined, in a [`BlendComponent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum BlendOperation {
    /// `source + destination`
    #[default]
    Add,
    /// `source - destination`
    Subtract,
    /// `destination - source`
    ReverseSubtract,
    /// The smallest. The factors are not used.
    Min,
    /// The greatest. The factors are not used.
    Max,
}
