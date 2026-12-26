//! The containers made by the methods of [`UiDrawer`]: a scroll area, a splitter, a group box, a bar, a side panel...
use super::*;

/// The rectangle of `rect` (in the world) where its top is `top` from the top of `rect`, `height` high.
fn from_top(rect: Rect2, y_up: bool, top: float, height: float) -> Rect2 {
    Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y + rect.size.y - top - height } else { rect.pos.y + top }), vec2(rect.size.x, height))
}

/// See [`UiDrawer::ui_scroll_area`].
pub(crate) fn scroll_area<D: UiDrawer>(ui: &mut D, size: UiVec) -> UiScope<'_, D> {
    let alloc = ui.ui_alloc(size);
    let (id, rect) = (alloc.id, alloc.rect);
    let style = ui.ui_style();
    let y_up = ui.ui_current().y_up;
    let bar = ui.ui_world(&style.scroll.bar);
    let content_id = id.child_hint(UiID::hash_hint("content"));
    let content = ui.with_ui(|ui| ui.memory.sizes.get(&content_id).copied()).unwrap_or(Vec2::ZERO);
    let mut offset = ui.with_ui(|ui| ui.memory.positions.get(&id).copied()).unwrap_or(Vec2::ZERO);
    // The bars take their space only when the content is bigger.
    let vertical = content.y > rect.size.y;
    let horizontal = content.x > rect.size.x - if vertical { bar } else { 0. };
    let view = Rect2::new(vec2(rect.pos.x, if y_up && horizontal { rect.pos.y + bar } else { rect.pos.y }), vec2(rect.size.x - if vertical { bar } else { 0. }, rect.size.y - if horizontal { bar } else { 0. }));
    let max = (content - view.size).max(Vec2::ZERO);

    let interaction = ui.ui_interact(&alloc, UiSense::SCROLL.with_pan(UiFingerAxes::new(max.x > 0., max.y > 0.)));
    let input = ui.ui_input();
    if ui.with_ui(|ui| ui.memory.scroll_hot == Some(id)) {
        let step = ui.ui_world(&style.text.body) * 3.;
        let wheel = if input.modifiers.is_shift() { vec2(input.wheel.y, input.wheel.x) } else { input.wheel };
        offset -= vec2(-wheel.x, wheel.y) * step;
    }
    // The content follows the finger.
    if let Some(UiGesture { scroll, .. }) = ui.ui_gesture(id) {
        offset -= vec2(scroll.x, if y_up { -scroll.y } else { scroll.y });
        ui.with_ui(|ui| ui.memory.stop_fling(id, offset.x <= 0. || offset.x >= max.x, offset.y <= 0. || offset.y >= max.y));
    }
    // The thumbs, dragged.
    let world_delta = {
        let a = ui.ui_pixel_to_world(Vec2::ZERO);
        let b = ui.ui_pixel_to_world(input.delta);
        b - a
    };
    let mut thumbs = [None, None];
    for (axis, shown) in [(0, horizontal), (1, vertical)] {
        if !shown {
            continue;
        }
        let track = if axis == 0 {
            Rect2::new(vec2(view.pos.x, if y_up { rect.pos.y } else { view.pos.y + view.size.y }), vec2(view.size.x, bar))
        } else {
            Rect2::new(vec2(view.pos.x + view.size.x, view.pos.y), vec2(bar, view.size.y))
        };
        let (length, visible, total, scrolled) = if axis == 0 { (track.size.x, view.size.x, content.x, offset.x) } else { (track.size.y, view.size.y, content.y, offset.y) };
        let thumb_length = (length * visible / total.max(0.0001)).clamp(bar.min(length), length);
        let coef = if total > visible { scrolled / (total - visible) } else { 0. };
        let start = coef.clamp(0., 1.) * (length - thumb_length);
        let thumb = if axis == 0 {
            Rect2::new(vec2(track.pos.x + start, track.pos.y), vec2(thumb_length, bar))
        } else if y_up {
            Rect2::new(vec2(track.pos.x, track.pos.y + track.size.y - start - thumb_length), vec2(bar, thumb_length))
        } else {
            Rect2::new(vec2(track.pos.x, track.pos.y + start), vec2(bar, thumb_length))
        };
        let thumb_alloc = UiAlloc { id: id.child(axis as u32), outer: track, rect: track, clip: ui.ui_clip_of(track, alloc.clip), align: None };
        let thumb_interaction = ui.ui_interact(&thumb_alloc, UiSense::DRAG);
        ui.ui_cursor_drag(&thumb_interaction);
        if thumb_interaction.is_down() && length > thumb_length {
            let ratio = (total - visible) / (length - thumb_length);
            if axis == 0 {
                offset.x += world_delta.x * ratio;
            } else {
                offset.y += if y_up { -world_delta.y } else { world_delta.y } * ratio;
            }
        }
        thumbs[axis] = Some((thumb_interaction.look, track, thumb, thumb_alloc.clip));
    }
    offset = offset.max(Vec2::ZERO).min(max);
    ui.with_ui(|ui| ui.memory.positions.insert(id, offset));
    for (look, track, thumb, clip) in thumbs.into_iter().flatten() {
        if clip.size.x > 0 && clip.size.y > 0 {
            let mut clip = ui.ui_clip(clip);
            clip.ui_paint(|theme, ui, style| theme.scrollbar(ui, style, &look, track, thumb));
        }
    }
    let _ = interaction;

    // The content, moved by the scroll: it overflows, and its size is kept for the next frame.
    let moved = Rect2::new(vec2(view.pos.x - offset.x, if y_up { view.pos.y + offset.y } else { view.pos.y - offset.y }), view.size);
    ui.ui_find_area(id, view, None);
    let clip = ui.ui_clip_of(view, alloc.clip);
    let container = UiContainer::new(content_id, moved, UiAxis::Y, y_up, clip).with_overflow(true);
    ui.ui_push_container(container).with_on_end(|ui| {
        remember_content_size(ui);
        ui.with_ui(|ui| ui.memory.find.as_mut().map(UiFind::end_area));
    })
}

/// See [`UiDrawer::ui_splitter`].
pub(crate) fn splitter<D: UiDrawer>(ui: &mut D, size: UiVec, axis: UiSeparatorAxis, part: &mut float) -> [UiAlloc; 2] {
    let alloc = ui.ui_alloc(size);
    let (id, rect) = (alloc.id, alloc.rect);
    let current = ui.ui_current();
    let axis = axis.resolve(rect.size, current.axis);
    let style = ui.ui_style();
    let handle = ui.ui_world(&style.area.handle) * 0.6;
    let length = axis.of(rect.size);
    *part = part.clamp(0., 1.);
    // Along `y`, the first part is at the top.
    let first_length = ((length - handle) * *part).max(0.);
    let handle_rect = match axis {
        UiAxis::X => Rect2::new(vec2(rect.pos.x + first_length, rect.pos.y), vec2(handle, rect.size.y)),
        UiAxis::Y => from_top(rect, current.y_up, first_length, handle),
    };
    let handle_alloc = UiAlloc { id: id.child(2), outer: handle_rect, rect: handle_rect, clip: ui.ui_clip_of(handle_rect, alloc.clip), align: None };
    let interaction = ui.ui_interact(&handle_alloc, UiSense::DRAG);
    ui.ui_cursor_over(&interaction, if axis == UiAxis::X { UiCursor::ColResize } else { UiCursor::RowResize });
    if interaction.is_down()
        && let Some(cursor) = ui.ui_input().cursor.map(|cursor| ui.ui_pixel_to_world(cursor))
        && length > handle
    {
        let along = match axis {
            UiAxis::X => cursor.x - rect.pos.x,
            UiAxis::Y if current.y_up => rect.pos.y + rect.size.y - cursor.y,
            UiAxis::Y => cursor.y - rect.pos.y,
        };
        *part = ((along - handle / 2.) / (length - handle)).clamp(0., 1.);
    }
    if handle_alloc.is_visible() {
        let look = interaction.look;
        let mut clip = ui.ui_clip(handle_alloc.clip);
        clip.ui_paint(|theme, ui, style| theme.splitter(ui, style, &look, handle_rect));
    }
    let first_length = ((length - handle) * *part).max(0.);
    let second_length = (length - handle - first_length).max(0.);
    let (first, second) = match axis {
        UiAxis::X => (Rect2::new(rect.pos, vec2(first_length, rect.size.y)), Rect2::new(vec2(rect.pos.x + first_length + handle, rect.pos.y), vec2(second_length, rect.size.y))),
        UiAxis::Y => (from_top(rect, current.y_up, 0., first_length), from_top(rect, current.y_up, first_length + handle, second_length)),
    };
    let mut part = |index: u32, part: Rect2| UiAlloc { id: id.child(index), outer: part, rect: part, clip: ui.ui_clip_of(part, alloc.clip), align: None };
    [part(0, first), part(1, second)]
}

/// See [`UiDrawer::ui_group_box`].
pub(crate) fn group_box<D: UiDrawer, T: UiFormat>(ui: &mut D, size: UiVec, title: T) -> UiScope<'_, D> {
    let alloc = ui.ui_alloc(size);
    let rect = alloc.rect;
    let style = ui.ui_style();
    let y_up = ui.ui_current().y_up;
    let text_size = ui.ui_world(&style.text.caption);
    let padding = ui.ui_world(&UiVec::splat(style.padding));
    let title = ui.ui_str(title);
    // The border starts in the middle of the title.
    let border = Rect2::new(vec2(rect.pos.x, if y_up { rect.pos.y } else { rect.pos.y + text_size / 2. }), vec2(rect.size.x, (rect.size.y - text_size / 2.).max(0.)));
    if alloc.is_visible() {
        let look = ui.ui_look(&alloc);
        let mut clip = ui.ui_clip(alloc.clip);
        clip.with_ui_str(title, |clip, title| {
            let width = clip.text_size(title, text_size).x;
            let title_rect = from_top(Rect2::new(vec2(rect.pos.x + padding.x, rect.pos.y), vec2(width + padding.x, rect.size.y)), y_up, 0., text_size);
            let pos = vec2(title_rect.pos.x + padding.x / 2., if y_up { title_rect.pos.y + title_rect.size.y } else { title_rect.pos.y });
            clip.ui_paint(|theme, ui, style| {
                theme.group_box(ui, style, border, title_rect);
                theme.text(ui, style, &look, UiTextKind::Caption, title, pos, text_size);
            });
        });
    }
    let inner = from_top(rect, y_up, text_size + padding.y * 0.5, (rect.size.y - text_size - padding.y * 1.5).max(0.));
    let inner = Rect2::new(vec2(inner.pos.x + padding.x, inner.pos.y), vec2((inner.size.x - padding.x * 2.).max(0.), inner.size.y));
    let clip = ui.ui_clip_of(inner, alloc.clip);
    ui.ui_container_in(&UiAlloc { rect: inner, clip, ..alloc }, UiSeparatorAxis::Y)
}

/// See [`UiDrawer::ui_aspect_ratio`].
pub(crate) fn aspect_ratio<D: UiDrawer>(ui: &mut D, size: UiVec, ratio: float, align: UiAlign) -> UiScope<'_, D> {
    let alloc = ui.ui_alloc(size);
    let rect = alloc.rect;
    let ratio = ratio.max(0.0001);
    let inner_size = if rect.size.x / rect.size.y.max(0.0001) > ratio { vec2(rect.size.y * ratio, rect.size.y) } else { vec2(rect.size.x, rect.size.x / ratio) };
    let inner = Rect2::new(rect.pos + (rect.size - inner_size) * align.0, inner_size);
    let clip = ui.ui_clip_of(inner, alloc.clip);
    ui.ui_container_in(&UiAlloc { rect: inner, clip, ..alloc }, UiSeparatorAxis::Current)
}

/// See [`UiDrawer::ui_bar`].
pub(crate) fn bar<D: UiDrawer>(ui: &mut D, at_end: bool) -> UiScope<'_, D> {
    // As high as a button with its margin, in the padding of the panel.
    let style = ui.ui_style();
    let button = UiButton::new(UiText::new("A")).ui_size(ui);
    let button = ui.ui_world(&button).y;
    let margin = ui.ui_world(&style.margin.y) * style.margin_coef;
    let height = UiFloat::value(button + (ui.ui_world(&style.padding) + margin) * 2.);
    if at_end {
        ui.ui_at_end();
    }
    ui.ui_set_margin_coef(0.);
    let along = ui.ui_axis();
    let size = match along {
        UiAxis::Y => UiVec::new(UiFloat::ZERO, height),
        UiAxis::X => UiVec::new(height, UiFloat::ZERO),
    };
    let alloc = ui.ui_alloc(size);
    let axis = match along {
        UiAxis::Y => UiSeparatorAxis::X,
        UiAxis::X => UiSeparatorAxis::Y,
    };
    ui.ui_panel_in(&alloc, axis)
}

/// See [`UiDrawer::ui_side_panel`].
pub(crate) fn side_panel<'a, D: UiDrawer>(ui: &'a mut D, side: UiSide, size: UiFloat, open: &mut bool) -> Option<UiScope<'a, D>> {
    let id = ui.ui_next_id();
    let time = ui.ui_style().toggle.time * 2.;
    let shown = ui.ui_animate(id, if *open { 1. } else { 0. }, time);
    if shown <= 0. {
        ui.ui_alloc_world(Vec2::ZERO);
        return None;
    }
    if ui.ui_input().cancel && *open {
        *open = false;
    }
    let current = ui.ui_current();
    let rect = current.rect;
    let size = ui.ui_world(&size);
    let length = size * shown;
    let placed = match (side, current.y_up) {
        (UiSide::Left, _) => Rect2::new(vec2(rect.pos.x - size + length, rect.pos.y), vec2(size, rect.size.y)),
        (UiSide::Right, _) => Rect2::new(vec2(rect.pos.x + rect.size.x - length, rect.pos.y), vec2(size, rect.size.y)),
        (UiSide::Top, true) | (UiSide::Bottom, false) => Rect2::new(vec2(rect.pos.x, rect.pos.y + rect.size.y - length), vec2(rect.size.x, size)),
        (UiSide::Top, false) | (UiSide::Bottom, true) => Rect2::new(vec2(rect.pos.x, rect.pos.y - size + length), vec2(rect.size.x, size)),
    };
    let axis = match side {
        UiSide::Left | UiSide::Right => UiSeparatorAxis::Y,
        UiSide::Top | UiSide::Bottom => UiSeparatorAxis::X,
    };
    ui.ui_set_next_world(Some(placed)).ui_set_margin_coef(0.);
    let alloc = ui.ui_alloc(UiVec::ZERO);
    ui.ui_interact(&UiAlloc { id: id.child_hint(UiID::hash_hint("cover")), ..alloc }, UiSense::COVER);
    Some(ui.ui_panel_in(&alloc, axis))
}

/// See [`UiDrawer::ui_property`].
pub(crate) fn property<D: UiDrawer, T: UiFormat>(ui: &mut D, name: T) -> UiScope<'_, D> {
    let style = ui.ui_style();
    let alloc = ui.ui_alloc(UiVec::new(UiFloat::ZERO, style.field.size.y));
    let rect = alloc.rect;
    let label_width = rect.size.x * style.list.label;
    let name = ui.ui_str(name);
    let label = Rect2::new(rect.pos, vec2(label_width, rect.size.y));
    draw_content(ui, alloc.id, label, alloc.clip, UiAlign::LEFT, &UiText::new(name));
    // The value takes its margin in the row, like out of it: its container has the margins of the row, so a field in it is as
    // high as the row, not clipped.
    let outer = alloc.outer;
    let x = rect.pos.x + label_width;
    let value = Rect2::new(vec2(x, outer.pos.y), vec2((outer.pos.x + outer.size.x - x).max(0.), outer.size.y));
    let current = ui.ui_current();
    let clip = ui.ui_clip_of(value, current.clip);
    ui.ui_push_container(UiContainer::new(alloc.id.child_hint(UiID::hash_hint("value")), value, UiAxis::X, current.y_up, clip))
}

/// See [`UiDrawer::ui_dim`].
pub(crate) fn dim<D: UiDrawer>(ui: &mut D, amount: float) {
    let root = ui.ui_root();
    let clip = ui.ui_clip_of(root, Rect2i::new(vec2i(-100_000, -100_000), vec2i(200_000, 200_000)));
    let alloc = UiAlloc { id: UiID(UiID::hash_hint("dim")), outer: root, rect: root, clip, align: None };
    ui.ui_interact(&alloc, UiSense::COVER);
    let mut whole = ui.ui_clip(clip);
    whole.ui_paint(|theme, ui, style| theme.dim(ui, style, root, amount));
}
