//! Native UI windows share the GPU, with their own renderer and UI memory.
use super::*;
use std::{cell::RefCell, collections::HashMap};
use crate::event_loop::window::experimental::WinitWindowID;
use crate::app::AppInternalEventLoop;

struct Native {
    window: Option<AppWindow>,
    graphics: Option<Graphics>,
    ui: UiState<UiDrawTheme>,
    size: Vec2i,
    position: Vec2i,
    level: crate::event_loop::window::WindowLevel,
    closable: bool,
    resizable: bool,
    requested: bool,
    closed: bool,
}
thread_local! {
    static WINDOWS: RefCell<HashMap<UiID, Native>> = RefCell::new(HashMap::new());
    static GEOMETRY: RefCell<HashMap<UiID, Rect2>> = RefCell::new(HashMap::new());
    static ACTIVE: RefCell<Vec<UiID>> = const { RefCell::new(Vec::new()) };
}

fn scoped_id(id: UiID) -> UiID {
    ACTIVE.with_borrow(|stack| stack.last().map_or(id, |parent| parent.child_hint(id.0)))
}

fn client_position(window: &AppWindow) -> Option<Vec2> {
    window.lib_winit_window().inner_position().ok().map(|pos| vec2(pos.x as float, pos.y as float))
}

fn parent_position() -> Option<Vec2> {
    if let Some(id) = ACTIVE.with_borrow(|stack| stack.last().copied()) {
        return WINDOWS.with_borrow(|windows| windows.get(&id).and_then(|native| native.window.as_ref()).and_then(client_position));
    }
    CurrentWindow::try_with(client_position).flatten()
}

pub(crate) fn geometry(local_id: UiID, _mode: UiWindowMode, proposed: Rect2) -> Rect2 {
    let id = scoped_id(local_id);
    let origin = parent_position();
    let actual = WINDOWS.with_borrow(|windows| windows.get(&id).and_then(|native| native.window.as_ref())
        .map(|window| {
            let pos = origin.zip(client_position(window)).map(|(origin, position)| position - origin)
                .unwrap_or(proposed.pos);
            Rect2::new(pos, window.size().to_float())
        }));
    let rect = actual.unwrap_or(proposed);
    GEOMETRY.with_borrow_mut(|geometry| geometry.insert(id, Rect2::new(origin.unwrap_or_default() + rect.pos, rect.size)));
    rect
}

pub(crate) fn begin_frame() {
    GEOMETRY.with_borrow_mut(HashMap::clear);
    WINDOWS.with_borrow_mut(|windows| {
        for window in windows.values_mut() { window.requested = false; }
    });
}

pub(crate) fn resolution() -> Option<(Vec2, Option<Vec2>)> {
    let id = ACTIVE.with_borrow(|stack| stack.last().copied())?;
    WINDOWS.with_borrow(|windows| windows.get(&id)?.window.as_ref().map(|w| (w.size().to_float(), w.current_monitor().map(|monitor| monitor.size().to_float()))))
}

pub(crate) fn begin<'a, C: Drawable<Draw>>(draw: &'a mut Draw, descriptor: &UiWindow<C>, open: &mut bool) -> Option<UiScope<'a, Draw>> {
    let local_id = draw.ui_next_id();
    let id = scoped_id(local_id);
    let size = descriptor.size.unwrap_or(draw.ui_style().window.size).to_pixel_in(&draw.ui_resolution()).max(Vec2i::splat(1));
    let rect = GEOMETRY.with_borrow(|geometry| geometry.get(&id).copied()).unwrap_or(Rect2::new(parent_position().unwrap_or_default(), size.to_float()));
    let size = rect.size.to_int().max(Vec2i::splat(1));
    draw.with_ui(|ui| {
        if let Some(parent) = ui.layout.containers.last_mut() { parent.children += 1; }
        ui.layout.next = Default::default();
    });
    let ready = WINDOWS.with_borrow_mut(|windows| {
        let native = windows.entry(id).or_insert_with(|| Native {
            window: None, graphics: None, ui: UiState::new(), size, position: rect.pos.to_int(),
            level: descriptor.level, closable: descriptor.closable, resizable: descriptor.resizable, requested: true, closed: false,
        });
        if native.closed {
            *open = false;
            return false;
        }
        native.requested = true;
        native.closable = descriptor.closable;
        native.level = descriptor.level;
        let Some(window) = native.window.as_mut() else { return false; };
        if window.level() != descriptor.level { window.set_level(descriptor.level); }
        if window.is_closable() != descriptor.closable { window.set_closable(descriptor.closable); }
        window.fit_surface(true);
        let Some(surface) = window.surface() else { return false; };
        let graphics = native.graphics.as_mut().unwrap();
        graphics.begin_draw(surface);
        let pixels = surface.size().to_float().max(Vec2::ONE);
        // One world unit per pixel on both axes, independently of the aspect ratio.
        graphics.set_matrix(Mat4::from_scale(vec4(2. / pixels.x, 2. / pixels.y, 1., 1.)));
        native.ui.memory.touch_scale = window.scale_factor();
        native.ui.begin_frame(Time::since_launch().secs());
        draw.with_ui(|parent| {
            native.ui.set_style((*parent.style()).clone());
            native.ui.set_theme(parent.theme());
            native.ui.text = parent.text.clone();
            std::mem::swap(parent, &mut native.ui);
        });
        Draw::with(|current| std::mem::swap(current, graphics));
        true
    });
    if !ready { return None; }
    ACTIVE.with_borrow_mut(|stack| stack.push(id));
    let background = draw.ui_style().color.background;
    draw.ui_root().with_color(background).draw();
    // Draw the generic title content inside the window too; it need not be text.
    draw.ui_add(&descriptor.title);
    Some(draw.ui_container(UiVec::ZERO, descriptor.axis).with_on_end(end))
}

fn end(draw: &mut Draw) {
    let id = ACTIVE.with_borrow_mut(|stack| stack.pop()).expect("native UI scope");
    WINDOWS.with_borrow_mut(|windows| {
        let native = windows.get_mut(&id).unwrap();
        Draw::with(|current| {
            if !std::thread::panicking() {
                if let Some(surface) = native.window.as_ref().and_then(|window| window.surface()) {
                    current.end_draw(surface);
                }
            }
            std::mem::swap(current, native.graphics.as_mut().unwrap());
        });
        draw.with_ui(|current| std::mem::swap(current, &mut native.ui));
    });
}

pub(crate) fn finish_frame(event_loop: &mut AppInternalEventLoop<'_>) {
    WINDOWS.with_borrow_mut(|windows| {
        windows.retain(|_, native| native.requested);
        for native in windows.values_mut() {
            if native.window.is_some() { continue; }
            let mut param = crate::event_loop::window::WindowParam::default();
            param.title = "UiWindow".to_string();
            param.visible = false;
            param.position = Some(native.position);
            param.level = native.level;
            param.set_closable(native.closable);
            param.resizable = native.resizable;
            let Ok(mut window): Result<AppWindow, _> = event_loop.create_window(param) else { continue; };
            window.set_size(native.size);
            if let Some(client) = client_position(&window) {
                let inset = client - window.pos().to_float();
                window.set_pos(native.position - inset.to_int());
            }
            match Gpu.instance().create_surface(window.lib_winit_window()) {
                Ok(surface) => {
                    let surface = GpuSurfaceConfigured::from_surface(surface.into(), window.size().max(Vec2i::splat(1)));
                    window.replace_surface(Some(surface));
                    window.lib_winit_window().set_visible(true);
                    native.graphics = Some(Graphics::new());
                    native.window = Some(window);
                }
                Err(error) => { warn!("Can't create native UI surface: {error:?}"); }
            }
        }
    });
}

pub(crate) fn event(id: WinitWindowID, event: AppEventAction) -> Option<AppEventAction> {
    WINDOWS.with_borrow_mut(|windows| {
        let Some(native) = windows.values_mut().find(|native| native.window.as_ref().is_some_and(|window| window.lib_winit_window().id() == id)) else { return Some(event); };
        if let Some(window) = native.window.as_mut() { window.request_draw(); }
        match &event {
            AppEventAction::Window(WindowEvent::Close) => {
                if native.closable { native.closed = true; }
            }
            AppEventAction::Window(WindowEvent::Resize(_)) => {
                if let Some(window) = native.window.as_mut() { window.resize_surface(); }
            }
            _ => { let _ = native.ui.handle_event(event); }
        }
        None
    })
}

pub(crate) fn clear() {
    WINDOWS.with_borrow_mut(HashMap::clear);
    GEOMETRY.with_borrow_mut(HashMap::clear);
}
