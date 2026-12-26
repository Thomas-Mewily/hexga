use super::*;

/// A mouse, drawn with its buttons pressed: to show the controls, or to choose a button (it gives the button clicked). A text
/// can be written next to each button.
///
/// ```ignore
/// ui.ui_add(UiTutoMouse::new().with_labels(&[(MouseButton::Left, "Shoot"), (MouseButton::Right, "Aim")]));
/// // In the order of `MouseButton`: left, right, middle, back, forward.
/// ui.ui_add(UiTutoMouse::new().with_texts(&["Shoot", "Aim", "Change weapon"]));
/// // Or button by button.
/// let mut mouse = UiTutoMouse::new();
/// mouse.left.label = UiTutoLabel::new(UiTutoText::new("Shoot").with_color(Color::RED));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTutoMouse<'a> {
    pub left: UiTutoButton<'a, MouseButton>,
    pub right: UiTutoButton<'a, MouseButton>,
    /// The wheel.
    pub middle: UiTutoButton<'a, MouseButton>,
    pub back: UiTutoButton<'a, MouseButton>,
    pub forward: UiTutoButton<'a, MouseButton>,
    /// `None`: the height of a [`UiPlotStyle`].
    pub size: Option<UiVec>,
}
impl Default for UiTutoMouse<'_> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a> UiTutoMouse<'a> {
    /// The order of [`Self::with_texts`].
    pub const BUTTONS: [MouseButton; 5] = [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward];

    pub const fn new() -> Self {
        let mut middle = UiTutoButton::new(MouseButton::Middle);
        // To go under the label of the right button.
        middle.label.line = Some(UiTutoLine::new().with_diagonal(true));
        Self {
            left: UiTutoButton::new(MouseButton::Left),
            right: UiTutoButton::new(MouseButton::Right),
            middle,
            back: UiTutoButton::new(MouseButton::Back),
            forward: UiTutoButton::new(MouseButton::Forward),
            size: None,
        }
    }
    /// Shows these buttons pressed, and only them.
    pub fn with_pressed(mut self, pressed: &[MouseButton]) -> Self {
        for button in Self::BUTTONS {
            if let Some(part) = self.get_mut(button) {
                part.pressed = pressed.contains(&button);
            }
        }
        self
    }
    /// The text of each of these buttons. The others keep theirs.
    pub fn with_labels<T: Into<UiTutoText<'a>> + Copy>(mut self, labels: &[(MouseButton, T)]) -> Self {
        for (button, text) in labels {
            if let Some(part) = self.get_mut(*button) {
                part.label.text = Some((*text).into());
            }
        }
        self
    }
    /// The text of each button, in the order of [`Self::BUTTONS`]. An empty one isn't shown.
    pub fn with_texts<T: Into<UiTutoText<'a>> + Copy>(mut self, texts: &[T]) -> Self {
        for (button, text) in Self::BUTTONS.into_iter().zip(texts) {
            if let Some(part) = self.get_mut(button) {
                part.label.text = Some((*text).into());
            }
        }
        self
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
impl<'t> CollectionIndex<MouseButton> for UiTutoMouse<'t> {
    type Output = UiTutoButton<'t, MouseButton>;
    type Ref<'a>
        = &'a Self::Output
    where
        Self: 'a;
}
impl<'t> CollectionIndexMut<MouseButton> for UiTutoMouse<'t> {
    type OutputMut = UiTutoButton<'t, MouseButton>;
    type RefMut<'a>
        = &'a mut Self::OutputMut
    where
        Self: 'a;
}
impl Get<MouseButton> for UiTutoMouse<'_> {
    fn get<'a>(&'a self, button: MouseButton) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Some(match button {
            MouseButton::Left => &self.left,
            MouseButton::Right => &self.right,
            MouseButton::Middle => &self.middle,
            MouseButton::Back => &self.back,
            MouseButton::Forward => &self.forward,
            MouseButton::Other(_) => return None,
        })
    }
}
impl GetMut<MouseButton> for UiTutoMouse<'_> {
    fn get_mut<'a>(&'a mut self, button: MouseButton) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        Some(match button {
            MouseButton::Left => &mut self.left,
            MouseButton::Right => &mut self.right,
            MouseButton::Middle => &mut self.middle,
            MouseButton::Back => &mut self.back,
            MouseButton::Forward => &mut self.forward,
            MouseButton::Other(_) => return None,
        })
    }
}
impl<D: UiDrawer> Drawable<D> for UiTutoMouse<'_> {
    /// The button clicked.
    type Output = UiOutput<Option<MouseButton>>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let frame = DeviceFrame::new(alloc.rect, 1.6, float::INFINITY, ui.ui_current().y_up);
        // Half of the gap between the parts, and where the buttons end.
        let (gap, split) = (0.02, 0.72);
        let (button, side, wheel) = (vec2(0.25 - gap / 2., split / 2.), vec2(0.055, 0.12), vec2(0.08, 0.18));
        // Each button: its center, its half size, and how high the line to its label leaves the mouse.
        let parts = [
            (&self.left, button, button, button.y),
            (&self.forward, vec2(0.1, 0.905), side, 0.905),
            (&self.back, vec2(0.1, 1.17), side, 1.17),
            (&self.right, vec2(1. - button.x, button.y), button, button.y),
            // Under the label of the right button.
            (&self.middle, vec2(0.501, 0.42), wheel, 0.42 + 0.22),
        ];
        let (clicked, looks) = frame.interact(ui, &alloc, parts.map(|(part, center, radius, _)| (center, radius, part.pressed)));
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                let base = device_color(style);
                // The two buttons, round on their outer corner, and the rest of the body, round at the bottom.
                let mut shape = [Vec2::ZERO; 19];
                shape[..16].copy_from_slice(&arc::<16>(vec2(0.5 - gap, 0.5), vec2(0.5 - gap, 0.5), 0.5, 0.75));
                shape[16..].copy_from_slice(&[vec2(0.5 - gap, split), vec2(0., split), vec2(0., 0.5)]);
                ui.fill_polygon(&shape.map(|p| frame.at(p)), part_color(style, &looks[0], base));
                ui.fill_polygon(&shape.map(|p| frame.at(vec2(1. - p.x, p.y))), part_color(style, &looks[3], base));
                let mut shape = [Vec2::ZERO; 34];
                shape[..2].copy_from_slice(&[vec2(0., split + gap * 2.), vec2(1., split + gap * 2.)]);
                shape[2..18].copy_from_slice(&arc::<16>(vec2(0.5, 1.1), Vec2::splat(0.5), 0., 0.25));
                shape[18..].copy_from_slice(&arc::<16>(vec2(0.5, 1.1), Vec2::splat(0.5), 0.25, 0.5));
                ui.fill_polygon(&shape.map(|p| frame.at(p)), base);
            });
            clip.ui_paint(|_, ui, style| {
                // On the body: the wheel, and the buttons on the side.
                for i in [1, 2, 4] {
                    let (_, center, radius, _) = parts[i];
                    DrawWith::new(part_color(style, &looks[i], style.color.background), RoundedRect::pill(frame.shape(center, radius))).draw_in(ui);
                }
            });
            frame.labels(&mut *clip, &look, parts.map(|(part, center, _, line)| TutoAnchor { from: center, line, label: &part.label }));
            let beside = parts.into_iter().filter(|(part, ..)| part.label.offset.is_some());
            frame.labels_beside(&mut *clip, &look, beside.map(|(part, center, radius, _)| TutoBeside { center, radius, named: false, offset: Vec2::ZERO, label: &part.label }));
        }
        UiOutput::new(clicked.map(|i| parts[i].0.button), alloc.id, alloc.rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiTutoMouse<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| UiVec::new(UiFloat::ZERO, ui.ui_style().plot.size.y))
    }
}
