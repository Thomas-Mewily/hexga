//! Shared bounds for number controls: hard limits and editable display bounds.
use super::*;
use std::ops::{Range, RangeInclusive};

/// Hard limits contain the editable slider bounds. All endpoints are finite, ordered, and inclusive.
/// Pass by value or shared reference for fixed bounds; pass `&mut` to show min/max editors beside a slider.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiRange {
    pub min: float,
    pub max: float,
    pub ui_min: float,
    pub ui_max: float,
}
impl UiRange {
    pub fn new(range: impl UiRangeSource) -> Self { range.bounds().normalized() }
    pub fn with_ui(mut self, range: impl UiRangeSource) -> Self {
        let bounds = range.bounds();
        self.ui_min = bounds.ui_min;
        self.ui_max = bounds.ui_max;
        self.normalized()
    }
    pub fn normalized(mut self) -> Self {
        let finite = |value: float, fallback: float| if value.is_finite() { value } else { fallback };
        self.min = finite(self.min, 0.);
        self.max = finite(self.max, 1.);
        if self.min > self.max { std::mem::swap(&mut self.min, &mut self.max); }
        self.ui_min = finite(self.ui_min, self.min).clamp(self.min, self.max);
        self.ui_max = finite(self.ui_max, self.max).clamp(self.ui_min, self.max);
        self
    }
}

/// A finite inclusive range for UI controls. `a..b` uses its endpoints as slider limits too; floating-point sliders do not
/// perform discrete iteration. Use `a..=b` when the inclusive endpoints should be explicit.
/// A mutable standard range edits its own bounds; use [`UiRange`] to retain separate hard limits.
pub trait UiRangeSource {
    fn bounds(&self) -> UiRange;
    fn editable_bounds(&self) -> UiRange { self.bounds() }
    fn set_ui_bounds(&mut self, min: float, max: float);
    fn is_editable(&self) -> bool { false }
}
impl UiRangeSource for UiRange {
    fn bounds(&self) -> UiRange { self.normalized() }
    fn set_ui_bounds(&mut self, min: float, max: float) {
        self.ui_min = min;
        self.ui_max = max;
        *self = self.normalized();
    }
}
macro_rules! standard_range {
    ($ty:ty, $start:expr, $end:expr, $make:expr) => {
        impl UiRangeSource for $ty {
            fn bounds(&self) -> UiRange {
                let min = ($start)(self);
                let max = ($end)(self);
                UiRange { min, max, ui_min: min, ui_max: max }.normalized()
            }
            fn editable_bounds(&self) -> UiRange {
                UiRange { min: float::MIN, max: float::MAX, ..self.bounds() }
            }
            fn set_ui_bounds(&mut self, min: float, max: float) { *self = ($make)(min, max); }
        }
    };
}
standard_range!(RangeInclusive<float>, |r: &RangeInclusive<float>| *r.start(), |r: &RangeInclusive<float>| *r.end(), |min, max| min..=max);
standard_range!(Range<float>, |r: &Range<float>| r.start, |r: &Range<float>| r.end, |min, max| min..max);
standard_range!((float, float), |r: &(float, float)| r.0, |r: &(float, float)| r.1, |min, max| (min, max));
impl<R: UiRangeSource + ?Sized> UiRangeSource for &R {
    fn bounds(&self) -> UiRange { (**self).bounds() }
    fn set_ui_bounds(&mut self, _: float, _: float) {}
}
impl<R: UiRangeSource + ?Sized> UiRangeSource for &mut R {
    fn bounds(&self) -> UiRange { (**self).editable_bounds() }
    fn is_editable(&self) -> bool { true }
    fn set_ui_bounds(&mut self, min: float, max: float) { (**self).set_ui_bounds(min, max); }
}

/// Edits bound endpoints in a row; called only for a mutable range.
pub(crate) fn edit_range_bounds<D: UiDrawer>(ui: &mut D, range: &mut impl UiRangeSource) -> UiRange {
    let mut bounds = range.bounds().normalized();
    let width = ui.ui_remaining().size.x * 0.2;
    let size = UiVec::new(UiFloat::value(width), UiFloat::ZERO);
    ui.ui_id("minimum").ui_set_next_size(size);
    bounds.ui_min = UiNumberInput::new(bounds.ui_min).with_range(bounds.min, bounds.ui_max).show(ui).value.value;
    ui.ui_id("maximum").ui_at_end().ui_set_next_size(size);
    bounds.ui_max = UiNumberInput::new(bounds.ui_max).with_range(bounds.ui_min, bounds.max).show(ui).value.value;
    bounds = bounds.normalized();
    range.set_ui_bounds(bounds.ui_min, bounds.ui_max);
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editable_bounds_cannot_escape_hard_limits_or_cross() {
        let mut range = UiRange::new(0. ..=100.);
        range.set_ui_bounds(-20., 120.);
        assert_eq!((range.ui_min, range.ui_max), (0., 100.));
        range.set_ui_bounds(80., 20.);
        assert_eq!((range.ui_min, range.ui_max), (80., 80.));
        assert_eq!((range.min, range.max), (0., 100.));
        range.set_ui_bounds(float::NAN, float::INFINITY);
        assert_eq!((range.ui_min, range.ui_max), (0., 100.));
    }
    #[test]
    fn ranges_support_owned_shared_and_mutable_forms() {
        let mut range = 0. ..=1.;
        assert!(!range.is_editable());
        assert!(!(&range).is_editable());
        let editable = &mut range;
        assert!(editable.is_editable());
        editable.set_ui_bounds(-2., 2.);
        assert_eq!(range, -2. ..=2.);
        let limits = UiRange::new(0. ..=100.).with_ui(20. ..=80.);
        assert_eq!(limits.bounds().ui_min, 20.);
    }
}
