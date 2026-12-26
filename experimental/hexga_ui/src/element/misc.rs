//! Small elements made by the methods of [`UiDrawer`] (a badge, a rating, a breadcrumb, the steps of a process, a carousel, a
//! floating text), and the ones of the games ([`UiRadialMenu`], [`UiDialogueBox`]).
use super::*;

/// The middle left of a text `size` high, at `x` on the line through `center_y`.
fn text_pos<D: UiDrawer>(ui: &D, x: float, center_y: float, size: float, y_up: bool) -> Vec2 {
    let size = ui.text_size("A", size).y;
    vec2(x, center_y + if y_up { size / 2. } else { -size / 2. })
}

/// The points of a star of 5 branches.
fn star(center: Vec2, radius: float, y_up: bool) -> [Vec2; 10] {
    let tau = std::f32::consts::TAU as float;
    std::array::from_fn(|i| {
        let angle = tau * i as float / 10. - tau / 4.;
        let r = if i % 2 == 0 { radius } else { radius * 0.45 };
        center + vec2(angle.cos(), if y_up { -angle.sin() } else { angle.sin() }) * r
    })
}

/// See [`UiDrawer::ui_badge`].
pub(crate) fn badge<D: UiDrawer, T: UiFormat>(ui: &mut D, element: Rect2, text: T) {
    let style = ui.ui_style();
    let y_up = ui.ui_current().y_up;
    let size = ui.ui_world(&style.text.caption) * 0.85;
    let text = ui.ui_str(text);
    ui.with_ui_str(text, |ui, text| {
        let width = if text.is_empty() { size * 0.7 } else { (ui.text_size(text, size).x + size * 0.6).max(size * 1.2) };
        let height = if text.is_empty() { size * 0.7 } else { size * 1.2 };
        let corner = vec2(element.pos.x + element.size.x, if y_up { element.pos.y + element.size.y } else { element.pos.y });
        let rect = Rect2::new(corner - vec2(width * 0.6, height * 0.4), vec2(width, height));
        let parent = ui.ui_current().clip;
        let clip = ui.ui_clip_of(rect, parent);
        let mut scope = ui.ui_clip(clip);
        scope.ui_paint(|theme, ui, style| {
            theme.badge(ui, style, rect);
            let width = ui.text_size(text, size).x;
            DrawWith::new(style.color.on_accent, DrawTextUpright::new(text, text_pos(ui, rect.center().x - width / 2., rect.center().y, size, y_up), size)).draw_in(ui);
        });
    });
}

/// See [`UiDrawer::ui_rating`].
pub(crate) fn rating<D: UiDrawer>(ui: &mut D, value: &mut u32, max: u32) -> UiOutput<bool> {
    let style = ui.ui_style();
    let side = style.toggle.size;
    let side_world = ui.ui_world(&side);
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::value(side_world * max as float), side));
    let y_up = ui.ui_current().y_up;
    let before = *value;
    let mut hovered = None;
    let mut stars = Vec::with_capacity(max as usize);
    for i in 0..max {
        let rect = Rect2::new(vec2(alloc.rect.pos.x + i as float * side_world, alloc.rect.pos.y), vec2(side_world, alloc.rect.size.y));
        let star_alloc = UiAlloc { id: alloc.id.child(i), outer: rect, rect, clip: ui.ui_clip_of(rect, alloc.clip), align: None };
        let interaction = ui.ui_interact(&star_alloc, UiSense::CLICK);
        ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        if interaction.is_clicked() {
            // A click on the current one removes it.
            *value = if *value == i + 1 { i } else { i + 1 };
        }
        if interaction.is_hot() {
            hovered = Some(i + 1);
        }
        stars.push((rect, interaction.look));
    }
    if alloc.is_visible() {
        let shown = hovered.unwrap_or(*value);
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|_, ui, style| {
            for (i, (rect, look)) in stars.iter().enumerate() {
                let on = (i as u32) < shown;
                let color = if on { style.color.accent.lerp(style.color.text, if hovered.is_some() { 0.25 } else { 0. }) } else { style.color.surface_for(look) };
                // Only the convex polygons are filled: a branch at a time.
                let points = star(rect.center(), rect.size.x.min(rect.size.y) * 0.45, y_up);
                for i in 0..5 {
                    ui.fill_polygon(&[rect.center(), points[(i * 2 + 9) % 10], points[i * 2], points[i * 2 + 1]], color);
                }
            }
        });
    }
    UiOutput::new(*value != before, alloc.id, alloc.rect)
}

/// See [`UiDrawer::ui_breadcrumb`].
pub(crate) fn breadcrumb<D: UiDrawer, T: std::fmt::Display>(ui: &mut D, parts: &[T]) -> UiOutput<Option<usize>> {
    // As high as a chip with its margin.
    let style = ui.ui_style();
    let chip = UiCheckbox::new(false).with_text("A").with_look(UiToggleLook::Chip).ui_size(ui);
    let margin = ui.ui_world(&style.margin.y) * style.margin_coef;
    let height = UiFloat::value(ui.ui_world(&chip).y + margin * 2.);
    let mut row = ui.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
    let (id, rect) = (row.id(), row.rect());
    let mut clicked = None;
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            row.ui_set_margin_coef(0.3).ui_align(UiAlign::CENTER).ui_text(">");
        }
        let text = row.ui_str(part);
        row.ui_id(("part", i));
        let last = i + 1 == parts.len();
        let output = row.ui_add(UiCheckbox::new(last).with_text(text).with_look(UiToggleLook::Chip));
        if output.value.changed && !last {
            clicked = Some(i);
        }
    }
    drop(row);
    UiOutput::new(clicked, id, rect)
}

/// See [`UiDrawer::ui_stepper`].
pub(crate) fn stepper<D: UiDrawer, T: std::fmt::Display>(ui: &mut D, steps: &[T], current: usize) -> UiOutput<Option<usize>> {
    let style = ui.ui_style();
    let height = ui.ui_world(&style.button.size.y) * 1.6;
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, UiFloat::value(height)));
    let (id, rect) = (alloc.id, alloc.rect);
    let y_up = ui.ui_current().y_up;
    let count = Ord::max(steps.len(), 1);
    let width = rect.size.x / count as float;
    let radius = (height * 0.25).min(width * 0.3);
    let caption = ui.ui_world(&style.text.caption);
    let circle_y = if y_up { rect.pos.y + rect.size.y - radius * 1.2 } else { rect.pos.y + radius * 1.2 };
    let mut clicked = None;
    for (i, step) in steps.iter().enumerate() {
        let center = vec2(rect.pos.x + (i as float + 0.5) * width, circle_y);
        let part = Rect2::new(vec2(rect.pos.x + i as float * width, rect.pos.y), vec2(width, rect.size.y));
        let part_alloc = UiAlloc { id: id.child(i as u32), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None };
        let interaction = ui.ui_interact(&part_alloc, UiSense::CLICK);
        // Only the steps already done can be clicked: to go back.
        if i < current {
            ui.ui_cursor_over(&interaction, UiCursor::Pointer);
        }
        if interaction.is_clicked() && i < current {
            clicked = Some(i);
        }
        if !part_alloc.is_visible() {
            continue;
        }
        let look = interaction.look;
        let number = ui.ui_str(i + 1);
        let name = ui.ui_str(step);
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|_, ui, style| {
            let line = ui.ui_world(&style.line) * 1.5;
            if i + 1 < steps.len() {
                let color = if i < current { style.color.accent } else { style.color.border };
                ui.stroke_path(&[center + vec2(radius, 0.), center + vec2(width - radius, 0.)], false, line, 0., color);
            }
            let color = if i < current { style.color.accent } else if i == current { style.color.accent.lerp(style.color.text, 0.2) } else { style.color.surface_for(&look) };
            DrawWith::new(color, DrawEllipse::new(center, Vec2::splat(radius))).draw_in(ui);
        });
        clip.with_ui_str(number, |clip, number| {
            let width = clip.text_size(number, caption).x;
            clip.ui_paint(|_, ui, style| DrawWith::new(if i <= current { style.color.on_accent } else { style.color.text }, DrawTextUpright::new(number, text_pos(ui, center.x - width / 2., center.y, caption, y_up), caption)).draw_in(ui));
        });
        clip.with_ui_str(name, |clip, name| {
            let text_width = clip.text_size(name, caption).x;
            let y = if y_up { center.y - radius * 1.2 - caption * 0.6 } else { center.y + radius * 1.2 + caption * 0.6 };
            let pos = vec2(center.x - text_width / 2., text_top(&*clip, y, caption, y_up));
            clip.ui_paint(|theme, ui, style| {
                if i == current {
                    theme.text(ui, style, &look, UiTextKind::Caption, name, pos, caption);
                } else {
                    theme.hint_text(ui, style, &look, name, pos, caption);
                }
            });
        });
    }
    UiOutput::new(clicked, id, rect)
}

/// The pages of a [`UiDrawer::ui_carousel`]: their number (`3`), or their names (`&["Shop", "Map"]`).
pub trait UiPages {
    /// How many there are.
    fn pages(&self) -> usize;
    /// The name of `page`, shown when the cursor is over its dot.
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result;
}
impl UiPages for usize {
    fn pages(&self) -> usize {
        *self
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        write!(writer, "{} / {self}", page + 1)
    }
}
impl<T: std::fmt::Display> UiPages for [T] {
    fn pages(&self) -> usize {
        self.len()
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        self.iter().nth(page).map_or(Ok(()), |name| write!(writer, "{name}"))
    }
}
impl<T: std::fmt::Display, const N: usize> UiPages for [T; N] {
    fn pages(&self) -> usize {
        N
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        self.as_slice().write_page(page, writer)
    }
}
impl<T: std::fmt::Display> UiPages for Vec<T> {
    fn pages(&self) -> usize {
        self.as_slice().pages()
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        self.as_slice().write_page(page, writer)
    }
}
impl<T: UiPages + ?Sized> UiPages for &T {
    fn pages(&self) -> usize {
        T::pages(self)
    }
    fn write_page(&self, page: usize, writer: &mut UiWriter<'_>) -> std::fmt::Result {
        T::write_page(self, page, writer)
    }
}

/// A part to click of the element `parent`, in `rect`: an arrow, a dot. It isn't focused itself: a click focuses `parent`.
pub(crate) fn part_to_click<D: UiDrawer>(ui: &mut D, parent: &UiAlloc, id: UiID, rect: Rect2, enabled: bool) -> (UiAlloc, UiInteraction) {
    let alloc = UiAlloc { id, outer: rect, rect, clip: ui.ui_clip_of(rect, parent.clip), align: None };
    let mut interaction = ui.ui_interact(&alloc, UiSense { keep_focus: true, ..UiSense::BLOCK });
    if interaction.pressed {
        ui.with_ui(|ui| ui.memory.focus_clicked(parent.id));
    }
    if enabled {
        ui.ui_cursor_over(&interaction, UiCursor::Pointer);
    }
    interaction.clicked &= enabled;
    (alloc, interaction)
}

/// See [`UiDrawer::ui_carousel`].
pub(crate) fn carousel<'a, D: UiDrawer>(ui: &'a mut D, size: UiVec, page: &mut usize, names: &impl UiPages) -> UiScope<'a, D> {
    let alloc = ui.ui_alloc(size);
    let (id, rect) = (alloc.id, alloc.rect);
    let style = ui.ui_style();
    let y_up = ui.ui_current().y_up;
    let pages = Ord::max(names.pages(), 1);
    *page = Ord::min(*page, pages - 1);
    let arrow = ui.ui_world(&style.button.size.y);
    let dots = arrow * 0.6;
    let interaction = ui.ui_interact(&alloc, UiSense::PAGES.with_drag(UiFingerAxes::Horizontal));
    ui.ui_cursor_drag(&interaction);
    match interaction.direction {
        Some(UiDirection::Left) => *page = page.saturating_sub(1),
        Some(UiDirection::Right) => *page = Ord::min(*page + 1, pages - 1),
        _ => {}
    }
    // The sides, as high as the carousel: the arrows are easy to click whatever its height.
    let before = *page;
    let sides = [(rect.pos.x, -1i32), (rect.pos.x + rect.size.x - arrow, 1)].map(|(x, delta)| {
        let side = Rect2::new(vec2(x, rect.pos.y), vec2(arrow, rect.size.y));
        let enabled = if delta < 0 { before > 0 } else { before + 1 < pages };
        let (alloc, interaction) = part_to_click(ui, &alloc, id.child((delta > 0) as u32), side, enabled);
        if interaction.is_clicked() {
            *page = (before as i32 + delta) as usize;
        }
        (alloc, interaction, delta)
    });
    // A swipe changes the page, also from a side.
    let swiping = [&interaction, &sides[0].1, &sides[1].1].iter().any(|part| part.is_down() || part.released);
    let swipe_id = id.child_hint(UiID::hash_hint("swipe"));
    let input = ui.ui_input();
    if swiping {
        let swiped = ui.with_ui(|ui| ui.memory.numbers.get(&swipe_id).copied()).unwrap_or(0.) + input.delta.x;
        ui.with_ui(|ui| ui.memory.numbers.insert(swipe_id, swiped));
    } else if let Some(swiped) = ui.with_ui(|ui| ui.memory.numbers.remove(&swipe_id)) {
        if swiped < -40. {
            *page = Ord::min(before + 1, pages - 1);
        } else if swiped > 40. {
            *page = before.saturating_sub(1);
        }
    }
    // The dots at the bottom, next to each other: a click goes to their page.
    let (y, width) = (if y_up { rect.pos.y } else { rect.pos.y + rect.size.y - dots }, (rect.size.x - arrow * 2.).max(0.));
    let step = (dots * 0.8).min(width / pages as float);
    let dot_rect = |i: usize| Rect2::new(vec2(rect.center().x + (i as float - pages as float / 2.) * step, y), vec2(step, dots));
    let dots_id = id.child_hint(UiID::hash_hint("dots"));
    let mut hot = None;
    for i in 0..pages {
        let (dot, interaction) = part_to_click(ui, &alloc, dots_id.child(i as u32), dot_rect(i), true);
        if interaction.is_clicked() {
            *page = i;
        }
        if interaction.is_hot() {
            hot = Some(i);
            let name = ui.ui_format(|writer| names.write_page(i, writer));
            ui.ui_tooltip(dot.id, name);
        }
    }
    for (side, interaction, delta) in sides {
        if side.is_visible() && if delta < 0 { *page > 0 } else { *page + 1 < pages } {
            let look = interaction.look;
            let (c, h) = (side.rect.center(), arrow * 0.15);
            let d = delta as float;
            let mut clip = ui.ui_clip(side.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.list_item(ui, style, &look, side.rect, false);
                theme.arrow(ui, style, &look, [c + vec2(-h * d, -h * 1.4), c + vec2(-h * d, h * 1.4), c + vec2(h * d, 0.)]);
            });
        }
    }
    if alloc.is_visible() {
        let current = *page;
        let mut clip = ui.ui_clip(alloc.clip);
        clip.ui_paint(|_, ui, style| {
            for i in 0..pages {
                let color = if i == current { style.color.accent } else if hot == Some(i) { style.color.text } else { style.color.border };
                let radius = (dots * if hot == Some(i) { 0.22 } else { 0.15 }).min(step / 2.);
                DrawWith::new(color, DrawEllipse::new(dot_rect(i).center(), Vec2::splat(radius))).draw_in(ui);
            }
        });
    }
    let inner = Rect2::new(vec2(rect.pos.x + arrow, if y_up { rect.pos.y + dots } else { rect.pos.y }), vec2((rect.size.x - arrow * 2.).max(0.), (rect.size.y - dots).max(0.)));
    let clip = ui.ui_clip_of(inner, alloc.clip);
    let current = ui.ui_current();
    ui.ui_push_container(UiContainer::new(id.child_hint(UiID::hash_hint(&("page", *page))), inner, UiAxis::Y, current.y_up, clip))
}

/// See [`UiDrawer::ui_floating_text`].
pub(crate) fn floating_text<D: UiDrawer, T: UiFormat>(ui: &mut D, pos: Vec2, text: T, age: Duration, duration: Duration) {
    let (age, duration) = (age.secs(), duration.secs());
    if age < 0. || age > duration {
        return;
    }
    let style = ui.ui_style();
    let y_up = ui.ui_current().y_up;
    let size = ui.ui_world(&style.text.title);
    let coef = age / duration.max(0.0001);
    let pos = pos + vec2(0., if y_up { size * 2. * coef } else { -size * 2. * coef });
    let text = ui.ui_str(text);
    ui.with_ui_str(text, |ui, text| {
        let width = ui.text_size(text, size).x;
        let fade = (1. - coef).min(coef * 8.).clamp(0., 1.);
        ui.ui_paint(|_, ui, style| {
            let at = text_pos(ui, pos.x - width / 2., pos.y, size, y_up);
            DrawWith::new(style.color.background.faded(fade), DrawTextUpright::new(text, at + vec2(size * 0.05, if y_up { -size * 0.05 } else { size * 0.05 }), size)).draw_in(ui);
            DrawWith::new(style.color.text.faded(fade), DrawTextUpright::new(text, at, size)).draw_in(ui);
        });
    });
}

/// Actions on a circle, to choose one quickly: with the direction of the cursor from its center, or of the stick of a gamepad.
/// Gives the action hot, and the one chosen (clicked, or `South` on a gamepad).
///
/// Draw it while a key or a button is held (it is often released to choose: then take its [`UiRadial::hot`]).
///
/// ```ignore
/// if held {
///     let output = ui.ui_add(UiRadialMenu::new(&["Heal", "Attack", "Defend", "Flee"])).value;
///     if let Some(action) = output.chosen {
///         act(action);
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiRadialMenu<'a, T> {
    pub items: &'a [T],
    /// `None`: a square as high as [`UiPlotStyle::size`].
    pub size: Option<UiVec>,
}
impl<'a, T> UiRadialMenu<'a, T> {
    pub const fn new(items: &'a [T]) -> Self {
        Self { items, size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
/// What a [`UiRadialMenu`] gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiRadial {
    /// The action pointed at.
    pub hot: Option<usize>,
    /// The action chosen in this frame.
    pub chosen: Option<usize>,
}
impl<D: UiDrawer, T: std::fmt::Display> Drawable<D> for UiRadialMenu<'_, T> {
    type Output = UiOutput<UiRadial>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let interaction = ui.ui_interact(&alloc, UiSense::CLICK);
        let input = ui.ui_input();
        let center = rect.center();
        let radius = rect.size.x.min(rect.size.y) / 2.;
        let count = Ord::max(self.items.len(), 1);
        let tau = std::f32::consts::TAU as float;
        // The direction, `y` going down: the stick first, else the cursor.
        let direction = if input.stick.length() > 0.4 {
            Some(input.stick)
        } else {
            input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor) - center).filter(|d| d.length() > radius * 0.25).map(|d| if y_up { vec2(d.x, -d.y) } else { d })
        };
        // The first item at the top, then clockwise.
        let hot = direction.map(|d| (((d.y.atan2(d.x) + tau / 4.).rem_euclid(tau) / tau * count as float + 0.5).floor() as usize) % count).filter(|_| !self.items.is_empty());
        let chosen = hot.filter(|_| interaction.clicked);
        if alloc.is_visible() {
            let look = interaction.look;
            let style = ui.ui_style();
            let text_size = ui.ui_world(&style.text.body);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                DrawWith::new(style.color.surface.faded(0.9), DrawEllipse::new(center, Vec2::splat(radius))).draw_in(ui);
                if let Some(hot) = hot {
                    let width = tau / count as float;
                    let (top, turn) = if y_up { (tau / 4., -1.) } else { (-tau / 4., 1.) };
                    let start = top + turn * (hot as float - 0.5) * width;
                    DrawWith::new(style.color.accent.faded(0.8), DrawArc::new(center, Vec2::splat(radius), start, start + turn * width).with_inner(0.35)).draw_in(ui);
                }
                DrawWith::new(style.color.background, DrawEllipse::new(center, Vec2::splat(radius * 0.3))).draw_in(ui);
            });
            for (i, item) in self.items.iter().enumerate() {
                let angle = tau * i as float / count as float - tau / 4.;
                let at = center + vec2(angle.cos(), if y_up { -angle.sin() } else { angle.sin() }) * radius * 0.68;
                let text = clip.ui_str(item);
                clip.with_ui_str(text, |clip, text| {
                    let width = clip.text_size(text, text_size).x;
                    let pos = vec2(at.x - width / 2., text_top(&*clip, at.y, text_size, y_up));
                    clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Body, text, pos, text_size));
                });
            }
        }
        UiOutput::new(UiRadial { hot, chosen }, id, rect)
    }
}
impl<D: UiDrawer, T: std::fmt::Display> UiElement<D> for UiRadialMenu<'_, T> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| UiVec::splat(ui.ui_style().plot.size.y))
    }
}

/// A text revealed char by char (a typewriter), with the name of who speaks, and the choices to answer once it is shown. A click
/// (or `Enter`, or `South`) shows it at once, then goes on.
///
/// The text restarts when the box wasn't drawn in the previous frame, or with another id ([`UiDrawer::ui_id`]).
///
/// ```ignore
/// ui.ui_id(line_index);
/// let output = ui.ui_add(UiDialogueBox::new("Hello, traveler.").with_speaker("Guard").with_choices(&["Hi", "Bye"])).value;
/// if output.next {
///     line_index += 1;
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiDialogueBox<'a> {
    pub text: &'a str,
    /// Who speaks: written over the text.
    pub speaker: &'a str,
    /// The answers, shown once the text is.
    pub choices: &'a [&'a str],
    /// The chars shown in a second.
    pub speed: float,
    /// `None`: all the width, 4 lines high.
    pub size: Option<UiVec>,
}
impl<'a> UiDialogueBox<'a> {
    pub const fn new(text: &'a str) -> Self {
        Self { text, speaker: "", choices: &[], speed: 40., size: None }
    }
    pub const fn with_speaker(self, speaker: &'a str) -> Self {
        Self { speaker, ..self }
    }
    pub const fn with_choices(self, choices: &'a [&'a str]) -> Self {
        Self { choices, ..self }
    }
    pub const fn with_speed(self, speed: float) -> Self {
        Self { speed, ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
}
/// What a [`UiDialogueBox`] gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiDialogue {
    /// All its text is shown.
    pub finished: bool,
    /// Clicked once finished, without choices: go to the next line.
    pub next: bool,
    /// The answer chosen.
    pub choice: Option<usize>,
}
impl<D: UiDrawer> Drawable<D> for UiDialogueBox<'_> {
    type Output = UiOutput<UiDialogue>;
    fn draw_in(&self, ui: &mut D) -> Self::Output {
        let size = self.ui_size(ui);
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let interaction = ui.ui_interact(&alloc, UiSense::CLICK);
        let skip_id = id.child_hint(UiID::hash_hint("skip"));
        let skipped = ui.with_ui(|ui| ui.memory.numbers.contains_key(&skip_id));
        let time = ui.ui_visible_time(id);
        let chars = self.text.chars().count();
        let shown = if skipped { chars } else { Ord::min((time * self.speed) as usize, chars) };
        let finished = shown >= chars;
        let mut output = UiDialogue { finished, next: false, choice: None };
        if interaction.clicked {
            if !finished {
                ui.with_ui(|ui| ui.memory.numbers.insert(skip_id, 1.));
            } else if self.choices.is_empty() {
                output.next = true;
                ui.with_ui(|ui| ui.memory.numbers.remove(&skip_id));
            }
        }
        if time <= 0. {
            ui.with_ui(|ui| ui.memory.numbers.remove(&skip_id));
        }
        let mut panel = ui.ui_panel_in(&alloc, UiSeparatorAxis::Y);
        if !self.speaker.is_empty() {
            panel.ui_title(self.speaker);
        }
        let end = self.text.char_indices().nth(shown).map_or(self.text.len(), |(i, _)| i);
        panel.ui_text(&self.text[..end]);
        if finished {
            for (i, choice) in self.choices.iter().enumerate() {
                panel.ui_id(("choice", i));
                if panel.ui_button(choice).is_clicked() {
                    output.choice = Some(i);
                    panel.with_ui(|ui| ui.memory.numbers.remove(&skip_id));
                }
            }
            if self.choices.is_empty() {
                panel.ui_at_end().ui_align(UiAlign::RIGHT).ui_text(">");
            }
        }
        drop(panel);
        UiOutput::new(output, id, rect)
    }
}
impl<D: UiDrawer> UiElement<D> for UiDialogueBox<'_> {
    fn ui_size(&self, ui: &mut D) -> UiVec {
        self.size.unwrap_or_else(|| {
            let style = ui.ui_style();
            let line = ui.ui_world(&style.text.body);
            let choices = self.choices.len() as float * ui.ui_world(&style.button.size.y) * 1.3;
            UiVec::new(UiFloat::ZERO, UiFloat::value(line * 6. + choices))
        })
    }
}
