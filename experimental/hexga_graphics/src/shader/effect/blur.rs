use super::*;

/// A 121-sample Gaussian blur of the first texture. `radius` is a normalized strength, clamped to `0..=1`.
/// At `1`, the kernel radius is 3% of the first texture's shorter side, so it scales with the displayed scene.
/// `0` leaves the texture unchanged. The Gaussian standard deviation is half the radius.
///
/// Its shader is the one of [`ShaderEffect`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Blur<T: Float = GpuFloat> {
    pub radius: T,
}
impl<T: Float> Blur<T> {
    pub fn new(radius: T) -> Self {
        Self { radius }
    }
}
