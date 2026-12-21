//! Converts the units that depend on the screen in pixels or in the unit of the world.
use super::*;

/// Measures a [`UiFloat`] with a [`UiResolution`], along one axis of the world. Used by [`UiConvert`].
pub trait UiResolutionMeasure<F: Float = float> {
    /// In pixels, along an axis of the world.
    fn pixels(&self, number: UiFloat<F>, pixel_per_unit: F) -> F;
    /// In the unit of the world, along an axis of the world. `0` when the world is flat along this axis.
    fn world(&self, number: UiFloat<F>, pixel_per_unit: F) -> F {
        if pixel_per_unit == F::ZERO { F::ZERO } else { self.pixels(number, pixel_per_unit) / pixel_per_unit }
    }
}
impl<F: Float> UiResolutionMeasure<F> for UiResolution<F> {
    fn pixels(&self, number: UiFloat<F>, pixel_per_unit: F) -> F {
        let part = |size: Vector2<F>, min: F, max: F| {
            let (smallest, largest) = if size.x < size.y { (size.x, size.y) } else { (size.y, size.x) };
            smallest * min + largest * max
        };
        number.pixel
            + number.value * pixel_per_unit
            + part(self.monitor, number.monitor_min, number.monitor_max)
            + part(self.window, number.window_min, number.window_max)
            + part(self.viewport, number.viewport_min, number.viewport_max)
    }
}

/// Converts a [`UiFloat`], a [`UiVec`] or a [`UiRect`] with a given [`UiResolution`].
///
/// A number on its own is along the `y` axis, like the height of a text.
pub trait UiConvert<F: Float = float> {
    type World;
    type Pixel;
    /// In the unit of the world.
    fn to_world_in(&self, scale: &UiResolution<F>) -> Self::World;
    /// In pixels, rounded to the nearest.
    fn to_pixel_in(&self, scale: &UiResolution<F>) -> Self::Pixel;
}
impl<F: Float> UiConvert<F> for UiFloat<F>
where
    int: CastFrom<F>,
{
    type World = F;
    type Pixel = int;
    fn to_world_in(&self, scale: &UiResolution<F>) -> F {
        scale.world(*self, scale.pixel_per_unit.y)
    }
    fn to_pixel_in(&self, scale: &UiResolution<F>) -> int {
        int::cast_from(scale.pixels(*self, scale.pixel_per_unit.y).round())
    }
}
impl<F: Float> UiConvert<F> for UiVecOf<F>
where
    int: CastFrom<F>,
{
    type World = Vector2<F>;
    type Pixel = Vec2i;
    fn to_world_in(&self, scale: &UiResolution<F>) -> Vector2<F> {
        Vector2::new(scale.world(self.x, scale.pixel_per_unit.x), scale.world(self.y, scale.pixel_per_unit.y))
    }
    fn to_pixel_in(&self, scale: &UiResolution<F>) -> Vec2i {
        let pixels = |number, pixel_per_unit: F| int::cast_from(scale.pixels(number, pixel_per_unit).round());
        Vec2i::new(pixels(self.x, scale.pixel_per_unit.x), pixels(self.y, scale.pixel_per_unit.y))
    }
}
impl<F: Float> UiConvert<F> for UiRectangle<F>
where
    int: CastFrom<F>,
{
    type World = Rectangle2<F>;
    type Pixel = Rect2i;
    fn to_world_in(&self, scale: &UiResolution<F>) -> Rectangle2<F> {
        Rectangle2::new(self.pos.to_world_in(scale), self.size.to_world_in(scale))
    }
    fn to_pixel_in(&self, scale: &UiResolution<F>) -> Rect2i {
        Rect2i::new(self.pos.to_pixel_in(scale), self.size.to_pixel_in(scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCALE: UiResolution = UiResolution { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(10., 20.) };

    #[test]
    fn each_unit_is_added() {
        let number = UiFloat { pixel: 3., value: 2., monitor_min: 0.1, monitor_max: 0.1, window_min: 0.1, window_max: 0.1, viewport_min: 0.1, viewport_max: 0.1 };
        assert_eq!(number.to_pixel_in(&SCALE), 3 + 40 + 108 + 192 + 60 + 80 + 40 + 60);
        let double = number + number;
        assert_eq!(double, number * 2.);
        assert_eq!(double / 2. - number, UiFloat::ZERO);
        assert_eq!([number, number].into_iter().sum::<UiFloat>(), double);
    }

    #[test]
    fn each_axis_has_its_own_scale() {
        let size = UiVec::splat(UiFloat::pixel(40.));
        assert_eq!(size.to_world_in(&SCALE), vec2(4., 2.));
        let rect = UiRect::new(UiVec::splat(UiFloat::value(1.)), size);
        assert_eq!(rect.to_pixel_in(&SCALE), rect2i(10, 20, 40, 40));
        assert_eq!(rect.to_world_in(&SCALE), rect2(1., 1., 4., 2.));
    }
}
