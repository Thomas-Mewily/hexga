//! Serializable, reusable themes and named presentation rules, independent of a renderer.
use super::*;
use std::collections::BTreeMap;

/// One reusable theme file: sizes/colors plus the drawing model (shapes, slices...).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiLayoutTheme<T = UiDefaultTheme> {
    pub name: String,
    pub style: UiStyle,
    pub theme: T,
}
impl<T: Default> Default for UiLayoutTheme<T> {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            style: UiStyle::default(),
            theme: T::default(),
        }
    }
}

/// A random style and a random theme: to find ideas. See [`UiStyle`] and [`UiPalette`].
impl<T: Random> Random for UiLayoutTheme<T> {
    fn random<R: RandomSource + ?Sized>(rng: &mut R) -> Self {
        Self { name: "Random".into(), style: UiStyle::random(rng), theme: T::random(rng) }
    }
}

/// Set, then multiply, then add. Negative `add` subtracts; units can be mixed.
/// Example: `(set: None, multiply: 1.2, add: (pixel: -2.0))`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiLengthEdit {
    pub set: Option<UiFloat>,
    pub multiply: float,
    pub add: UiFloat,
}
impl Default for UiLengthEdit {
    fn default() -> Self {
        Self {
            set: None,
            multiply: 1.,
            add: UiFloat::ZERO,
        }
    }
}
impl UiLengthEdit {
    pub fn apply(&self, current: UiFloat) -> UiFloat {
        self.set.unwrap_or(current) * self.multiply + self.add
    }
}

/// Local overrides, applied after choosing a theme. All unmentioned values inherit.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiStylePatch {
    pub scale: float,
    pub button_height: UiLengthEdit,
    pub text_size: UiLengthEdit,
    pub padding: UiLengthEdit,
    pub margin: UiLengthEdit,
    pub accent: Option<Color>,
    pub surface: Option<Color>,
    pub text_color: Option<Color>,
}
impl Default for UiStylePatch {
    fn default() -> Self {
        Self {
            scale: 1.,
            button_height: Default::default(),
            text_size: Default::default(),
            padding: Default::default(),
            margin: Default::default(),
            accent: None,
            surface: None,
            text_color: None,
        }
    }
}
impl UiStylePatch {
    pub fn apply(&self, style: &UiStyle) -> UiStyle {
        let mut style = style.scaled(self.scale);
        style.button.size.y = self.button_height.apply(style.button.size.y);
        style.text.body = self.text_size.apply(style.text.body);
        style.padding = self.padding.apply(style.padding);
        style.margin = style.margin.map(|v| self.margin.apply(v));
        if let Some(color) = self.accent {
            style.color.accent = color;
        }
        if let Some(color) = self.surface {
            style.color.surface = color;
        }
        if let Some(color) = self.text_color {
            style.color.text = color;
        }
        style
    }
}

/// Presentation of a semantic name, not application logic. `text` and `icon` are
/// reusable input instructions; application values (scores, clicks...) stay in code.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiWidgetLayout {
    /// Index into the catalog's theme files; None inherits the containing layout.
    pub theme: Option<usize>,
    pub text: Option<String>,
    /// Asset path, resolved relative to the project catalog file.
    pub icon: Option<String>,
    pub size: Option<UiVec>,
    pub align: Option<UiAlign>,
    pub axis: UiSeparatorAxis,
    /// How its concept is shown: only the look of this concept is used. None: the one asked by the code, else by the style.
    pub look: UiLookPatch,
    pub style: UiStylePatch,
}

/// A project catalog file. Theme paths are relative to this file (and may point
/// to a shared directory used by several projects).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default))]
pub struct UiLayoutFiles {
    pub themes: Vec<String>,
    pub default_theme: usize,
    pub widgets: BTreeMap<String, UiWidgetLayout>,
}
impl UiLayoutFiles {
    pub fn validate(&self) -> Result<(), String> {
        if self.themes.is_empty() || self.default_theme >= self.themes.len() {
            return Err("The catalog needs a theme and a valid default_theme index".into());
        }
        for (index, path) in self.themes.iter().enumerate() {
            if path.trim().is_empty() || self.themes[..index].contains(path) {
                return Err("Theme paths must be nonempty and unique".into());
            }
        }
        for (name, widget) in &self.widgets {
            if name.trim().is_empty() {
                return Err("Widget names cannot be empty".into());
            }
            if widget.theme.is_some_and(|index| index >= self.themes.len()) {
                return Err(format!("{name}: theme index is out of range"));
            }
            if !widget.style.scale.is_finite() || widget.style.scale <= 0. {
                return Err(format!("{name}: style scale must be finite and positive"));
            }
            for edit in [
                &widget.style.button_height,
                &widget.style.text_size,
                &widget.style.padding,
                &widget.style.margin,
            ] {
                if !edit.multiply.is_finite() || edit.multiply < 0. {
                    return Err(format!("{name}: length multiplier must be finite and nonnegative"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::*;
    use hexga_encoding::traits::{FromRon, ToRon};

    #[test]
    fn adjustments_inherit_set_scale_and_subtract() {
        let base = UiFloat::pixel(10.);
        assert_eq!(UiLengthEdit::default().apply(base), base);
        let edit = UiLengthEdit {
            set: Some(UiFloat::pixel(20.)),
            multiply: 1.5,
            add: UiFloat::pixel(-2.),
        };
        assert_eq!(edit.apply(base), UiFloat::pixel(28.));
        let patch = UiStylePatch {
            scale: 2.,
            button_height: edit,
            ..Default::default()
        };
        let original = UiStyle::default();
        let result = patch.apply(&original);
        assert_eq!(result.button.size.y, UiFloat::pixel(28.));
        assert_eq!(result.text.body, original.text.body * 2.);
        assert_eq!(result.color, original.color);
    }

    #[test]
    fn catalog_roundtrips_and_rejects_bad_references() {
        let mut catalog = UiLayoutFiles::default();
        assert!(catalog.validate().is_err());
        catalog.themes.push("shared/theme.ron".into());
        catalog.widgets.insert(
            "game_over".into(),
            UiWidgetLayout {
                theme: Some(0),
                text: Some("Try again".into()),
                ..Default::default()
            },
        );
        assert!(catalog.validate().is_ok());
        assert_eq!(UiLayoutFiles::from_ron(&catalog.to_ron().unwrap()).unwrap(), catalog);
        catalog.widgets.get_mut("game_over").unwrap().theme = Some(2);
        assert!(catalog.validate().is_err());
    }
}
