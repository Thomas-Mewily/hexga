use super::*;

/// A header that shows or hides its content when clicked, with an arrow: it opens and closes with an animation. Nested, with an
/// indent, they make a tree (a scene graph, the folders of a disk). One after the other, where opening one closes the others:
/// an accordion ([`UiDrawer::ui_accordion`]).
///
/// Several contents that can also be shown as tabs, as a list on the left...: [`UiSections`].
///
/// The content is in its scope, while it is open. Its height is measured at each frame, to animate it.
///
/// ```ignore
/// if let Some(mut content) = ui.ui_collapsing("Audio", &mut audio_open) {
///     content.ui_slider(&mut volume, 0. ..=1.);
/// }
/// // A node of a tree, without the content when it is a leaf.
/// if let Some(mut children) = UiCollapsing::new(UiText::new(&node.name)).with_leaf(node.children.is_empty()).show(ui, &mut node.open) {
///     draw_children(&mut *children, &mut node.children);
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiCollapsing<C = UiText> {
    /// After the arrow.
    pub label: C,
    /// Its content is moved to the right ([`UiListStyle::indent`]): a tree.
    pub indent: bool,
    /// Nothing to open: no arrow (a leaf of a tree). Its header can still be clicked.
    pub leaf: bool,
    /// Its header is highlighted: the node selected in a tree.
    pub selected: bool,
}
impl<C> UiCollapsing<C> {
    pub const fn new(label: C) -> Self {
        Self { label, indent: true, leaf: false, selected: false }
    }
    pub fn with_indent(self, indent: bool) -> Self {
        Self { indent, ..self }
    }
    pub fn with_leaf(self, leaf: bool) -> Self {
        Self { leaf, ..self }
    }
    pub fn with_selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }

    /// Draws its header, and changes `open` when it is clicked. While open (or closing), the next elements go in its content
    /// until the scope is dropped.
    pub fn show<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> Option<UiScope<'a, D>>
    where
        C: UiElement<D>,
    {
        self.show_with_header(ui, open).1
    }

    /// [`Self::show`], with what happened to its header: clicked, double clicked... Ex: to select a node of a tree.
    pub fn show_with_header<'a, D: UiDrawer>(&self, ui: &'a mut D, open: &mut bool) -> (UiInteraction, Option<UiScope<'a, D>>)
    where
        C: UiElement<D>,
    {
        let header = self.header(ui, 0., |clicked| {
            if clicked {
                *open = !*open;
            }
            *open
        });
        let indent = if self.indent { ui.ui_style().list.indent } else { UiFloat::ZERO };
        let indent = ui.ui_world(&indent);
        let content = (header.opened > 0.).then(|| measured_container(ui, header.alloc.id.child_hint(UiID::hash_hint("content")), indent, header.opened));
        (header.interaction, content)
    }

    /// Its header, with `kept` free at its end (a click there isn't for it). `open`: gives if it is open, from if it was clicked.
    pub(crate) fn header<D: UiDrawer>(&self, ui: &mut D, kept: float, open: impl FnOnce(bool) -> bool) -> UiCollapsingHeader
    where
        C: UiElement<D>,
    {
        let style = ui.ui_style();
        let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, style.list.item));
        let pressed = Rect2::new(alloc.rect.pos, vec2((alloc.rect.size.x - kept).max(0.), alloc.rect.size.y));
        let clip = ui.ui_clip_of(pressed, alloc.clip);
        let interaction = ui.ui_interact(&UiAlloc { rect: pressed, clip, ..alloc }, UiSense::CLICK);
        let is_open = open(interaction.is_clicked() && !self.leaf) && !self.leaf;
        let opened = ui.ui_animate(alloc.id, if is_open { 1. } else { 0. }, style.toggle.time * 1.5);
        let y_up = ui.ui_current().y_up;
        let rect = alloc.rect;
        let side = rect.size.y;
        if alloc.is_visible() {
            let look = interaction.look;
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.list_item(ui, style, &look, rect, self.selected);
                if !self.leaf {
                    // From the right (closed) to the bottom (open).
                    let c = vec2(rect.pos.x + side / 2., rect.center().y);
                    let h = side * 0.14;
                    let angle = Angle::from_turn(opened * 0.25 * if y_up { -1. } else { 1. });
                    let point = |x: float, y: float| c + rotate(vec2(x, y), angle);
                    theme.arrow(ui, style, &look, [point(-h, -h * 1.3), point(-h, h * 1.3), point(h, 0.)]);
                }
            });
        }
        let label_rect = Rect2::new(vec2(rect.pos.x + side, rect.pos.y), vec2((rect.size.x - side - kept).max(0.), rect.size.y));
        draw_content(ui, alloc.id, label_rect, alloc.clip, UiAlign::LEFT, &self.label);
        UiCollapsingHeader { alloc, interaction, opened }
    }
}

/// What [`UiCollapsing::header`] gives.
pub(crate) struct UiCollapsingHeader {
    pub alloc: UiAlloc,
    pub interaction: UiInteraction,
    /// From `0` (closed) to `1` (open).
    pub opened: float,
}

/// A container as high as its content was in the previous frame, times `opened`: the rest of the space the first time.
pub(crate) fn measured_container<D: UiDrawer>(ui: &mut D, id: UiID, indent: float, opened: float) -> UiScope<'_, D> {
    let remaining = ui.ui_remaining().size.y;
    let height = ui.with_ui(|ui| ui.memory.sizes.get(&id).map(|size| size.y)).unwrap_or(remaining);
    ui.ui_set_margin_coef(0.);
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, UiFloat::value((height * opened).max(0.0001))));
    let inner = Rect2::new(vec2(alloc.rect.pos.x + indent, alloc.rect.pos.y), vec2((alloc.rect.size.x - indent).max(0.), alloc.rect.size.y));
    let y_up = ui.ui_current().y_up;
    let container = UiContainer::new(id, inner, UiAxis::Y, y_up, ui.ui_clip_of(inner, alloc.clip)).with_overflow(true);
    ui.ui_push_container(container).with_on_end(remember_content_size::<D>)
}

/// `point` turned by `angle`.
fn rotate(point: Vec2, angle: Angle) -> Vec2 {
    let (cos, sin) = (angle.cos(), angle.sin());
    vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
}

/// At the end of a container that overflows: the size of its content is kept in [`UiMemory::sizes`], with its id (to animate
/// it, or to scroll it at the next frame).
pub(crate) fn remember_content_size<D: UiDrawer>(ui: &mut D) {
    ui.with_ui(|ui| {
        if let Some(container) = ui.layout.last_popped {
            ui.memory.sizes.insert(container.id, vec2(container.extent, container.used));
        }
    });
}
