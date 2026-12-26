//! The editors: of a curve ([`UiCurveEditor`]), of a gradient ([`UiGradientEditor`]), of a graph of nodes ([`UiNodeGraph`]),
//! of the keys of an animation ([`UiTimeline`]).
use super::*;

/// A handle of an editor: a small part dragged, at `center`, `radius` big.
fn handle<D: UiDrawer>(ui: &mut D, id: UiID, center: Vec2, radius: float, clip: Rect2i) -> UiInteraction {
    let rect = Rect2::new(center - Vec2::splat(radius), Vec2::splat(radius * 2.));
    let alloc = UiAlloc { id, outer: rect, rect, clip: ui.ui_clip_of(rect, clip), align: None };
    let interaction = ui.ui_interact(&alloc, UiSense::DRAG);
    ui.ui_cursor_drag(&interaction);
    interaction
}

/// The points of a curve from `(0, 0)` to `(1, 1)`, to drag: an easing, the speed of an animation. A double click adds a point,
/// a click with the other button removes one. The points are kept in the order they were added: the curve goes through them
/// from the left to the right.
///
/// ```ignore
/// let editor = UiCurveEditor::new().with_preview(|x| x * x);
/// editor.show(ui, &mut points);
/// let y = UiCurveEditor::sample(&points, 0.5, true);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct UiCurveEditor {
    /// A smooth curve through the points (Catmull-Rom), else straight lines.
    pub smooth: bool,
    /// Another curve drawn dimmed behind: ex: an easing of `hexga_easing`, to compare.
    pub preview: Option<fn(float) -> float>,
    /// `None`: a square as high as [`UiPlotStyle::size`].
    pub size: Option<UiVec>,
}
impl Default for UiCurveEditor {
    fn default() -> Self {
        Self::new()
    }
}
impl UiCurveEditor {
    pub const fn new() -> Self {
        Self { smooth: true, preview: None, size: None }
    }
    pub const fn with_smooth(self, smooth: bool) -> Self {
        Self { smooth, ..self }
    }
    pub const fn with_preview(self, preview: fn(float) -> float) -> Self {
        Self { preview: Some(preview), ..self }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    /// The `y` of the curve through `points` at `x`.
    pub fn sample(points: &[Vec2], x: float, smooth: bool) -> float {
        let mut sorted: Vec<Vec2> = points.to_vec();
        sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
        let Some(first) = sorted.first().copied() else { return x };
        let last = sorted[sorted.len() - 1];
        if x <= first.x {
            return first.y;
        }
        if x >= last.x {
            return last.y;
        }
        let i = sorted.windows(2).position(|pair| x >= pair[0].x && x <= pair[1].x).unwrap_or(0);
        let (p1, p2) = (sorted[i], sorted[i + 1]);
        let t = if p2.x > p1.x { (x - p1.x) / (p2.x - p1.x) } else { 0. };
        if !smooth {
            return p1.y + (p2.y - p1.y) * t;
        }
        let p0 = if i > 0 { sorted[i - 1] } else { p1 };
        let p3 = sorted.get(i + 2).copied().unwrap_or(p2);
        let (t2, t3) = (t * t, t * t * t);
        0.5 * (2. * p1.y + (-p0.y + p2.y) * t + (2. * p0.y - 5. * p1.y + 4. * p2.y - p3.y) * t2 + (-p0.y + 3. * p1.y - 3. * p2.y + p3.y) * t3)
    }

    /// Draws it, and moves the points dragged. Gives `true` when they changed.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, points: &mut Vec<Vec2>) -> UiOutput<bool> {
        let size = self.size.unwrap_or_else(|| UiVec::splat(ui.ui_style().plot.size.y));
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let style = ui.ui_style();
        let radius = ui.ui_world(&style.slider.thumb) * 0.7;
        let area = rect.crop_margin_intersect(Vec2::splat(radius));
        // From `(0, 0)` at the bottom left to `(1, 1)` at the top right.
        let to_world = |point: Vec2| to_corner(area, y_up, vec2(point.x, 1. - point.y));
        let input = ui.ui_input();
        let cursor = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        let to_curve = |world: Vec2| {
            let coef = from_corner(area, y_up, world);
            vec2(coef.x, 1. - coef.y)
        };
        let background = ui.ui_interact(&alloc, UiSense::BLOCK);
        let mut changed = false;
        let mut remove = None;
        let mut looks = Vec::with_capacity(points.len());
        for (i, point) in points.iter_mut().enumerate() {
            let interaction = handle(ui, id.child(i as u32), to_world(*point), radius * 1.5, alloc.clip);
            if interaction.is_down()
                && let Some(cursor) = cursor
            {
                let moved = to_curve(cursor);
                changed |= moved != *point;
                *point = moved;
            }
            if interaction.secondary_clicked {
                remove = Some(i);
            }
            looks.push(interaction.look);
        }
        if let Some(i) = remove.filter(|_| points.len() > 2) {
            points.remove(i);
            looks.remove(i);
            changed = true;
        }
        if background.double_clicked
            && let Some(cursor) = cursor
        {
            points.push(to_curve(cursor));
            looks.push(UiLook::default());
            changed = true;
        }
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.field(ui, style, &background.look, rect, false);
                let line = ui.ui_world(&style.line) * 0.5;
                for i in 1..4 {
                    let t = i as float / 4.;
                    ui.stroke_path(&[to_world(vec2(t, 0.)), to_world(vec2(t, 1.))], false, line, 0., style.color.border);
                    ui.stroke_path(&[to_world(vec2(0., t)), to_world(vec2(1., t))], false, line, 0., style.color.border);
                }
                const STEPS: usize = 64;
                let thickness = ui.ui_world(&style.plot.line);
                if let Some(preview) = self.preview {
                    let curve: Vec<Vec2> = (0..=STEPS).map(|i| i as float / STEPS as float).map(|x| to_world(vec2(x, preview(x)))).collect();
                    ui.stroke_path(&curve, false, thickness * 0.6, 0., style.color.text_dim.faded(0.6));
                }
                let curve: Vec<Vec2> = (0..=STEPS).map(|i| i as float / STEPS as float).map(|x| to_world(vec2(x, Self::sample(points, x, self.smooth)))).collect();
                ui.stroke_path(&curve, false, thickness, 0., style.color.accent);
                for (point, look) in points.iter().zip(&looks) {
                    theme.slider_thumb(ui, style, look, to_world(*point), Vec2::splat(radius));
                }
            });
        }
        UiOutput::new(changed, id, rect)
    }
}

/// The color of a gradient at `t`: between its stops (`(where, color)`, from `0` to `1`, in any order).
pub(crate) fn gradient_color(stops: &[(float, Color)], t: float) -> Color {
    let mut before: Option<(float, Color)> = None;
    let mut after: Option<(float, Color)> = None;
    for (at, color) in stops {
        if *at <= t && before.is_none_or(|(b, _)| *at >= b) {
            before = Some((*at, *color));
        }
        if *at >= t && after.is_none_or(|(a, _)| *at <= a) {
            after = Some((*at, *color));
        }
    }
    match (before, after) {
        (Some((a, ca)), Some((b, cb))) if b > a => ca.lerp(cb, (t - a) / (b - a)),
        (Some((_, color)), _) | (_, Some((_, color))) => color,
        _ => Color::rgba(0., 0., 0., 0.),
    }
}

/// The stops of the colors of a gradient, on a bar: dragged along it, a click selects one (its color is then changed with the
/// button under the bar), a double click on the bar adds one, a click with the other button removes one.
///
/// ```ignore
/// UiGradientEditor::new().show(ui, &mut stops);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiGradientEditor {
    /// `None`: all the width.
    pub size: Option<UiVec>,
}
impl UiGradientEditor {
    pub const fn new() -> Self {
        Self { size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }
    /// The color of `stops` at `t`.
    pub fn sample(stops: &[(float, Color)], t: float) -> Color {
        gradient_color(stops, t)
    }

    /// Draws it, and changes the stops. Gives `true` when they changed.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, stops: &mut Vec<(float, Color)>) -> UiOutput<bool> {
        let style = ui.ui_style();
        let bar_height = ui.ui_world(&style.field.size.y);
        let size = self.size.unwrap_or(UiVec::new(UiFloat::ZERO, UiFloat::value(bar_height * 1.8)));
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let radius = bar_height * 0.28;
        let bar = Rect2::new(vec2(rect.pos.x + radius, if y_up { rect.pos.y + rect.size.y - bar_height } else { rect.pos.y }), vec2((rect.size.x - radius * 2.).max(0.), bar_height));
        let handles_y = if y_up { bar.pos.y - radius * 1.2 } else { bar.pos.y + bar.size.y + radius * 1.2 };
        let selected_id = id.child_hint(UiID::hash_hint("selected"));
        let mut selected = ui.with_ui(|ui| ui.memory.numbers.get(&selected_id).map(|at| *at as usize));
        let cursor = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        let bar_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("bar")), outer: bar, rect: bar, clip: ui.ui_clip_of(bar, alloc.clip), align: None };
        let bar_interaction = ui.ui_interact(&bar_alloc, UiSense::BLOCK);
        let mut changed = false;
        let mut remove = None;
        let mut looks = Vec::with_capacity(stops.len());
        for (i, (at, _)) in stops.iter_mut().enumerate() {
            let interaction = handle(ui, id.child(i as u32), vec2(bar.pos.x + *at * bar.size.x, handles_y), radius * 1.3, alloc.clip);
            if interaction.pressed {
                selected = Some(i);
            }
            if interaction.is_down()
                && let Some(cursor) = cursor
            {
                *at = ((cursor.x - bar.pos.x) / bar.size.x.max(0.0001)).clamp(0., 1.);
                changed = true;
            }
            if interaction.secondary_clicked {
                remove = Some(i);
            }
            looks.push(interaction.look);
        }
        if let Some(i) = remove.filter(|_| stops.len() > 1) {
            stops.remove(i);
            looks.remove(i);
            selected = None;
            changed = true;
        }
        if bar_interaction.double_clicked
            && let Some(cursor) = cursor
        {
            let at = ((cursor.x - bar.pos.x) / bar.size.x.max(0.0001)).clamp(0., 1.);
            stops.push((at, gradient_color(stops, at)));
            looks.push(UiLook::default());
            selected = Some(stops.len() - 1);
            changed = true;
        }
        let selected = selected.filter(|i| *i < stops.len());
        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|_, ui, style| {
                paint_swatch(ui, style, bar, Color::rgba(0., 0., 0., 0.));
                const STEPS: usize = 48;
                let step = bar.size.x / STEPS as float;
                for i in 0..STEPS {
                    let t = (i as float + 0.5) / STEPS as float;
                    DrawWith::new(gradient_color(stops, t), Rect2::new(vec2(bar.pos.x + i as float * step, bar.pos.y), vec2(step * 1.05, bar.size.y))).draw_in(ui);
                }
                let line = ui.ui_world(&style.line);
                DrawOutline::new(bar).with_thickness(line).with_align(-1.).with_color(style.color.border).draw_in(ui);
                for (i, ((at, color), look)) in stops.iter().zip(&looks).enumerate() {
                    let c = vec2(bar.pos.x + at * bar.size.x, handles_y);
                    let border = if selected == Some(i) { style.color.accent } else { style.color.text.lerp(style.color.accent, look.hover) };
                    let tip = if y_up { radius * 1.6 } else { -radius * 1.6 };
                    ui.fill_polygon(&[c + vec2(-radius, 0.), c + vec2(radius, 0.), c + vec2(0., tip)], border);
                    DrawWith::new(border, DrawEllipse::new(c, Vec2::splat(radius))).draw_in(ui);
                    DrawWith::new(*color, DrawEllipse::new(c, Vec2::splat(radius * 0.7))).draw_in(ui);
                }
            });
        }
        // The color of the selected stop, under it.
        if let Some(i) = selected {
            let button_height = (rect.size.y - bar_height - radius * 2.6).max(radius * 2.);
            let x = (bar.pos.x + stops[i].0 * bar.size.x + radius * 1.6).min(rect.pos.x + rect.size.x - button_height * 2.);
            let y = if y_up { rect.pos.y } else { rect.pos.y + rect.size.y - button_height };
            ui.ui_id("color").ui_set_next_world(Some(Rect2::new(vec2(x, y), vec2(button_height * 2., button_height)))).ui_set_margin_coef(0.);
            let output = ui.ui_add(UiColorButton::new(stops[i].1).with_alpha(true));
            if output.value != stops[i].1 {
                stops[i].1 = output.value;
                changed = true;
            }
        }
        ui.with_ui(|ui| match selected {
            Some(i) => ui.memory.numbers.insert(selected_id, i as float),
            None => ui.memory.numbers.remove(&selected_id),
        });
        UiOutput::new(changed, id, rect)
    }
}

/// A node of a [`UiNodeGraph`]: a box with a title, its inputs on the left and its outputs on the right.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiNode {
    pub title: String,
    /// Its top left corner, from the top left corner of the graph, in the world (`y` going down).
    pub pos: Vec2,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}
impl UiNode {
    pub fn new(title: impl Into<String>, pos: Vec2) -> Self {
        Self { title: title.into(), pos, inputs: Vec::new(), outputs: Vec::new() }
    }
    pub fn with_inputs(self, inputs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { inputs: inputs.into_iter().map(Into::into).collect(), ..self }
    }
    pub fn with_outputs(self, outputs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { outputs: outputs.into_iter().map(Into::into).collect(), ..self }
    }
}

/// A wire of a [`UiNodeGraph`]: from an output of a node (`(node, output)`) to an input of another one (`(node, input)`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiLink {
    pub from: (usize, usize),
    pub to: (usize, usize),
}

/// Nodes linked by wires: a shader, a visual script, a dialogue. A node is moved by its title. A wire is dragged from an output
/// to an input (an input takes one wire: the new one replaces the old one). A click with the other button on an input removes
/// its wire. The background is dragged to move the whole graph.
///
/// ```ignore
/// let output = UiNodeGraph::new().show(ui, &mut nodes, &mut links);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiNodeGraph {
    /// A side of `0` takes all the remaining space of the container on this side.
    pub size: UiVec,
}
/// What a [`UiNodeGraph`] gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiGraphed {
    /// The node clicked in this frame.
    pub clicked: Option<usize>,
    /// The nodes or the wires changed.
    pub changed: bool,
}
impl UiNodeGraph {
    pub const fn new() -> Self {
        Self { size: UiVec::ZERO }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size, ..self }
    }

    /// Draws it, and changes the nodes and the wires.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, nodes: &mut [UiNode], links: &mut Vec<UiLink>) -> UiOutput<UiGraphed> {
        let alloc = ui.ui_alloc(self.size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let style = ui.ui_style();
        let row = ui.ui_world(&style.list.item);
        let text_size = ui.ui_world(&style.text.caption);
        let radius = row * 0.18;
        let mut output = UiGraphed::default();
        let input = ui.ui_input();
        let cursor = input.cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        let world_delta = ui.ui_pixel_to_world(input.delta) - ui.ui_pixel_to_world(Vec2::ZERO);
        let delta = vec2(world_delta.x, if y_up { -world_delta.y } else { world_delta.y });
        // The graph is moved by its background.
        let background = ui.ui_interact(&alloc, UiSense::DRAG);
        ui.ui_cursor_drag(&background);
        let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).copied()).unwrap_or(Vec2::ZERO);
        if background.is_down() {
            offset += delta;
        }
        ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
        let top = if y_up { rect.pos.y + rect.size.y } else { rect.pos.y };
        // A point of the graph (`y` going down) in the world.
        let at = |pos: Vec2| vec2(rect.pos.x + offset.x + pos.x, if y_up { top - offset.y - pos.y } else { top + offset.y + pos.y });
        let node_size = |ui: &mut D, node: &UiNode| {
            let widest = node.inputs.iter().chain(&node.outputs).map(|name| ui.text_size(name, text_size).x).fold(ui.text_size(&node.title, text_size).x, float::max);
            vec2(widest * if node.inputs.is_empty() || node.outputs.is_empty() { 1.3 } else { 2.2 } + row, row * (1 + Ord::max(node.inputs.len(), node.outputs.len())) as float)
        };
        let port = |node: &UiNode, size: Vec2, output: bool, index: usize| at(node.pos + vec2(if output { size.x } else { 0. }, row * (index as float + 1.5)));
        let sizes: Vec<Vec2> = nodes.iter().map(|node| node_size(ui, node)).collect();

        // The nodes, moved by their title, and their ports.
        let mut title_looks = Vec::with_capacity(nodes.len());
        for (n, node) in nodes.iter_mut().enumerate() {
            let size = sizes[n];
            let corner = at(node.pos);
            let title = Rect2::new(vec2(corner.x, if y_up { corner.y - row } else { corner.y }), vec2(size.x, row));
            let title_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("node", n))), outer: title, rect: title, clip: ui.ui_clip_of(title, alloc.clip), align: None };
            let interaction = ui.ui_interact(&title_alloc, UiSense::DRAG);
            ui.ui_cursor_drag(&interaction);
            if interaction.is_down() {
                node.pos += delta;
                output.changed |= delta != Vec2::ZERO;
            }
            if interaction.is_clicked() {
                output.clicked = Some(n);
            }
            title_looks.push(interaction.look);
        }
        let payload = |node: usize, index: usize| ((node as u64) << 32) | index as u64;
        let mut port_looks: Vec<(Vec2, UiLook, bool)> = Vec::new();
        for (n, node) in nodes.iter().enumerate() {
            for index in 0..node.outputs.len() {
                let center = port(node, sizes[n], true, index);
                let interaction = handle(ui, id.child_hint(UiID::hash_hint(&("out", n, index))), center, radius * 1.8, alloc.clip);
                ui.ui_drag(&interaction, Rect2::new(center, Vec2::ZERO), payload(n, index));
                port_looks.push((center, interaction.look, true));
            }
            for index in 0..node.inputs.len() {
                let center = port(node, sizes[n], false, index);
                let interaction = handle(ui, id.child_hint(UiID::hash_hint(&("in", n, index))), center, radius * 1.8, alloc.clip);
                let target = Rect2::new(center - Vec2::splat(radius * 1.8), Vec2::splat(radius * 3.6));
                if let Some(drag) = ui.ui_drop(target) {
                    let from = ((drag.payload >> 32) as usize, (drag.payload & 0xFFFF_FFFF) as usize);
                    if from.0 != n && from.0 < nodes.len() && drag.source == id.child_hint(UiID::hash_hint(&("out", from.0, from.1))) {
                        links.retain(|link| link.to != (n, index));
                        links.push(UiLink { from, to: (n, index) });
                        output.changed = true;
                    }
                }
                if interaction.secondary_clicked {
                    let before = links.len();
                    links.retain(|link| link.to != (n, index));
                    output.changed |= links.len() != before;
                }
                port_looks.push((center, interaction.look, false));
            }
        }
        // The wire being dragged.
        let dragged = ui.with_ui(|ui| ui.memory.drag).filter(|drag| drag.moved).and_then(|drag| {
            let from = ((drag.payload >> 32) as usize, (drag.payload & 0xFFFF_FFFF) as usize);
            (from.0 < nodes.len() && from.1 < nodes[from.0].outputs.len() && drag.source == id.child_hint(UiID::hash_hint(&("out", from.0, from.1)))).then(|| port(&nodes[from.0], sizes[from.0], true, from.1))
        });

        if alloc.is_visible() {
            let mut clip = ui.ui_clip(alloc.clip);
            let wire = |ui: &mut D, from: Vec2, to: Vec2, thickness: float, color: Color| {
                let bend = ((to.x - from.x).abs() * 0.5).max(row);
                let (c1, c2) = (from + vec2(bend, 0.), to - vec2(bend, 0.));
                let points: Vec<Vec2> = (0..=24)
                    .map(|i| {
                        let t = i as float / 24.;
                        let u = 1. - t;
                        from * (u * u * u) + c1 * (3. * u * u * t) + c2 * (3. * u * t * t) + to * (t * t * t)
                    })
                    .collect();
                ui.stroke_path(&points, false, thickness, 0., color);
            };
            clip.ui_paint(|theme, ui, style| {
                theme.panel(ui, style, rect);
                let thickness = ui.ui_world(&style.plot.line);
                for link in links.iter() {
                    let (Some(from), Some(to)) = (nodes.get(link.from.0), nodes.get(link.to.0)) else { continue };
                    wire(ui, port(from, sizes[link.from.0], true, link.from.1), port(to, sizes[link.to.0], false, link.to.1), thickness, style.color.accent);
                }
                if let (Some(from), Some(cursor)) = (dragged, cursor) {
                    wire(ui, from, cursor, thickness, style.color.text_dim);
                }
            });
            for (n, node) in nodes.iter().enumerate() {
                let size = sizes[n];
                let corner = at(node.pos);
                let body = Rect2::new(vec2(corner.x, if y_up { corner.y - size.y } else { corner.y }), size);
                let title = Rect2::new(vec2(corner.x, if y_up { corner.y - row } else { corner.y }), vec2(size.x, row));
                let look = title_looks[n];
                let half = clip.text_size("A", text_size).y / 2.;
                let text_at = |x: float, center_y: float| vec2(x, center_y + if y_up { half } else { -half });
                clip.ui_paint(|theme, ui, style| {
                    theme.window(ui, style, &look, body, title);
                    theme.text(ui, style, &look, UiTextKind::Caption, &node.title, text_at(title.pos.x + row * 0.3, title.center().y), text_size);
                    for (index, name) in node.inputs.iter().enumerate() {
                        let c = port(node, size, false, index);
                        theme.text(ui, style, &look, UiTextKind::Caption, name, text_at(c.x + radius * 2., c.y), text_size);
                    }
                    for (index, name) in node.outputs.iter().enumerate() {
                        let c = port(node, size, true, index);
                        let width = ui.text_size(name, text_size).x;
                        theme.text(ui, style, &look, UiTextKind::Caption, name, text_at(c.x - radius * 2. - width, c.y), text_size);
                    }
                });
            }
            clip.ui_paint(|_, ui, style| {
                for (center, look, out) in &port_looks {
                    let color = if *out { style.color.accent } else { style.color.text_dim };
                    DrawWith::new(color, DrawEllipse::new(*center, Vec2::splat(radius * (1. + look.hover * 0.4)))).draw_in(ui);
                }
            });
        }
        UiOutput::new(output, id, rect)
    }
}

/// A track of a [`UiTimeline`]: its name, and the times of its keys.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiTrack {
    pub name: String,
    /// The times of its keys, in seconds.
    pub keys: Vec<float>,
}
impl UiTrack {
    pub fn new(name: impl Into<String>, keys: impl Into<Vec<float>>) -> Self {
        Self { name: name.into(), keys: keys.into() }
    }
}

/// Tracks and their keys on an axis of time, with the cursor of the current time: to edit an animation. The ruler on the top
/// moves the cursor. A key is dragged along its track; a double click on a track adds a key; a click with the other button
/// removes one.
///
/// ```ignore
/// UiTimeline::new(4.).show(ui, &mut time, &mut tracks);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiTimeline {
    /// Its length, in seconds.
    pub duration: float,
    /// A side of `0` takes all the remaining space of the container on this side. `None`: all the width, a row for each track.
    pub size: Option<UiVec>,
}
impl UiTimeline {
    pub const fn new(duration: float) -> Self {
        Self { duration, size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size), ..self }
    }

    /// Draws it, and changes the time and the keys. Gives `true` when they changed.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, time: &mut float, tracks: &mut [UiTrack]) -> UiOutput<bool> {
        let style = ui.ui_style();
        let row = ui.ui_world(&style.list.item);
        let size = self.size.unwrap_or(UiVec::new(UiFloat::ZERO, UiFloat::value(row * (tracks.len() + 1) as float)));
        let alloc = ui.ui_alloc(size);
        let (id, rect) = (alloc.id, alloc.rect);
        let y_up = ui.ui_current().y_up;
        let text_size = ui.ui_world(&style.text.caption);
        // The widest name, at most half of it.
        let names = tracks.iter().fold(0., |widest: float, track| widest.max(ui.text_size(&track.name, text_size).x));
        let names = (names + text_size * 0.8).min(rect.size.x / 2.);
        let area = Rect2::new(vec2(rect.pos.x + names, rect.pos.y), vec2((rect.size.x - names).max(0.), rect.size.y));
        let duration = self.duration.max(0.0001);
        let x_of = |t: float| area.pos.x + (t / duration).clamp(0., 1.) * area.size.x;
        let t_of = |x: float| ((x - area.pos.x) / area.size.x.max(0.0001)).clamp(0., 1.) * duration;
        let row_rect = |i: usize| Rect2::new(vec2(area.pos.x, if y_up { rect.pos.y + rect.size.y - (i + 1) as float * row } else { rect.pos.y + i as float * row }), vec2(area.size.x, row));
        let cursor = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor));
        let mut changed = false;

        // The ruler moves the time.
        let ruler = row_rect(0);
        let ruler_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint("ruler")), outer: ruler, rect: ruler, clip: ui.ui_clip_of(ruler, alloc.clip), align: None };
        let ruler_interaction = ui.ui_interact(&ruler_alloc, UiSense::BLOCK.with_drag(UiFingerAxes::Horizontal));
        ui.ui_cursor_drag(&ruler_interaction);
        if ruler_interaction.is_down()
            && let Some(cursor) = cursor
        {
            *time = t_of(cursor.x);
            changed = true;
        }
        let radius = row * 0.25;
        let mut keys_looks: Vec<(Vec2, UiLook)> = Vec::new();
        for (i, track) in tracks.iter_mut().enumerate() {
            let line = row_rect(i + 1);
            let line_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("track", i))), outer: line, rect: line, clip: ui.ui_clip_of(line, alloc.clip), align: None };
            let line_interaction = ui.ui_interact(&line_alloc, UiSense::BLOCK);
            let mut remove = None;
            for (k, key) in track.keys.iter_mut().enumerate() {
                let center = vec2(x_of(*key), line.center().y);
                let interaction = handle(ui, id.child_hint(UiID::hash_hint(&("key", i, k))), center, radius * 1.4, alloc.clip);
                if interaction.is_down()
                    && let Some(cursor) = cursor
                {
                    *key = t_of(cursor.x);
                    changed = true;
                }
                if interaction.secondary_clicked {
                    remove = Some(k);
                }
                keys_looks.push((vec2(x_of(*key), line.center().y), interaction.look));
            }
            if let Some(k) = remove {
                track.keys.remove(k);
                changed = true;
            }
            if line_interaction.double_clicked
                && let Some(cursor) = cursor
            {
                track.keys.push(t_of(cursor.x));
                changed = true;
            }
        }
        if alloc.is_visible() {
            let look = ui.ui_look(&alloc);
            let mut clip = ui.ui_clip(alloc.clip);
            clip.ui_paint(|theme, ui, style| {
                theme.panel(ui, style, rect);
                let line = ui.ui_world(&style.line) * 0.5;
                for i in 0..tracks.len() {
                    let track = row_rect(i + 1);
                    let edge = if y_up { track.pos.y + track.size.y } else { track.pos.y };
                    ui.stroke_path(&[vec2(rect.pos.x, edge), vec2(rect.pos.x + rect.size.x, edge)], false, line, 0., style.color.border);
                }
                // A tick each second, or each tenth of the duration.
                let step = if duration <= 10. { 1. } else { (duration / 10.).ceil() };
                let mut t = 0.;
                while t <= duration + 0.0001 {
                    let x = x_of(t);
                    let height = ruler.size.y * 0.35;
                    let bottom = if y_up { ruler.pos.y } else { ruler.pos.y + ruler.size.y };
                    ui.stroke_path(&[vec2(x, bottom), vec2(x, if y_up { bottom + height } else { bottom - height })], false, line * 2., 0., style.color.text_dim);
                    t += step;
                }
                for (center, key_look) in &keys_looks {
                    let r = radius * (1. + key_look.hover * 0.3);
                    let color = if key_look.active { style.color.accent } else { style.color.text.lerp(style.color.accent, 0.5) };
                    ui.fill_polygon(&[*center + vec2(0., r), *center + vec2(r, 0.), *center + vec2(0., -r), *center + vec2(-r, 0.)], color);
                }
                let x = x_of(*time);
                ui.stroke_path(&[vec2(x, rect.pos.y), vec2(x, rect.pos.y + rect.size.y)], false, line * 3., 0., style.color.accent);
            });
            let half = clip.text_size("A", text_size).y / 2.;
            let text_at = |x: float, center_y: float| vec2(x, center_y + if y_up { half } else { -half });
            let now = clip.ui_str(ui_format!("{:.2}s", *time));
            clip.with_ui_str(now, |clip, now| clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Caption, now, text_at(rect.pos.x + text_size * 0.3, ruler.center().y), text_size)));
            for (i, track) in tracks.iter().enumerate() {
                let line = row_rect(i + 1);
                clip.ui_paint(|theme, ui, style| theme.text(ui, style, &look, UiTextKind::Caption, &track.name, text_at(rect.pos.x + text_size * 0.3, line.center().y), text_size));
            }
        }
        UiOutput::new(changed, id, rect)
    }
}
