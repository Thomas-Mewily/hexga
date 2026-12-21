use super::*;

/// An invisible part of the ui that reads the input: it can be hot (under the cursor) and active (held down), and it can be
/// clicked. What a [`UiButton`] is made of, without its look.
///
/// ```ignore
/// // Clicks on a picture.
/// let area = ui.ui_add(UiAreaPressable::new(size));
/// if area.is_clicked() {
///     selected = Some(picture);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiAreaPressable {
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
    /// What it reacts to: the clicks by default.
    pub sense: UiSense,
}
impl UiAreaPressable {
    pub const fn new(size: UiVec) -> Self {
        Self { size, sense: UiSense::CLICK }
    }
    pub const fn with_sense(self, sense: UiSense) -> Self {
        Self { sense, ..self }
    }
}
impl<D: UiDrawer> Drawable<D> for UiAreaPressable {
    type Output = UiOutput<UiInteraction>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let alloc = ui.ui_alloc(self.size);
        UiOutput::new(ui.ui_interact(&alloc, self.sense), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiAreaPressable {
    fn ui_size(&self, _: &mut D) -> UiVec {
        self.size
    }
}

/// What a [`UiAreaToggle`] did: its new state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiToggled {
    /// The new state.
    pub checked: bool,
    /// It was clicked in this frame: [`Self::checked`] changed.
    pub changed: bool,
    pub interaction: UiInteraction,
}

/// An invisible part of the ui that is checked or not, and changes when clicked. What a [`UiCheckbox`] is made of, without its
/// look.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiAreaToggle {
    pub checked: bool,
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
}
impl UiAreaToggle {
    pub const fn new(checked: bool, size: UiVec) -> Self {
        Self { checked, size }
    }
}
impl<D: UiDrawer> Drawable<D> for UiAreaToggle {
    type Output = UiOutput<UiToggled>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        UiAreaPressable::new(self.size).draw_in(ui).map(|interaction| UiToggled {
            checked: self.checked != interaction.clicked,
            changed: interaction.clicked,
            interaction,
        })
    }
}
impl<D: UiDrawer> UiElement<D> for UiAreaToggle {
    fn ui_size(&self, _: &mut D) -> UiVec {
        self.size
    }
}
