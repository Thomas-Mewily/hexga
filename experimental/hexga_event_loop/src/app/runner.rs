use super::*;

#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct EventLoopParam {
    /// Controls the blocking behavior of the event loop
    pub control_flow: AppControlFlow,
    /// Translated unhandled KeyEvent into KeyboardEvent during event processing
    pub shortcut: AppShortcut,
}

pub trait WithAppParam: WithAppShortcut {
    fn control_flow(&self) -> AppControlFlow;
    fn with_control_flow(self, control_flow: AppControlFlow) -> Self;
}

impl WithAppShortcut for EventLoopParam {
    fn exit_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.exit
    }

    fn with_exit_shortcut(mut self, exit: Option<KeyShortcut>) -> Self {
        self.shortcut.exit = exit;
        self
    }

    fn copy_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.copy
    }

    fn with_copy_shortcut(mut self, copy: Option<KeyShortcut>) -> Self {
        self.shortcut.copy = copy;
        self
    }

    fn paste_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.paste
    }

    fn with_paste_shortcut(mut self, paste: Option<KeyShortcut>) -> Self {
        self.shortcut.paste = paste;
        self
    }

    fn cut_shortcut(&self) -> Option<KeyShortcut> {
        self.shortcut.cut
    }

    fn with_cut_shortcut(mut self, cut: Option<KeyShortcut>) -> Self {
        self.shortcut.cut = cut;
        self
    }
}

impl WithAppParam for EventLoopParam {
    fn control_flow(&self) -> AppControlFlow {
        self.control_flow
    }

    fn with_control_flow(mut self, control_flow: AppControlFlow) -> Self {
        self.control_flow = control_flow;
        self
    }
}

impl HasMut<AppControlFlow> for EventLoopParam {
    fn retrive_mut(&mut self) -> &mut AppControlFlow {
        &mut self.control_flow
    }
}

impl HasMut<AppShortcut> for EventLoopParam {
    fn retrive_mut(&mut self) -> &mut AppShortcut {
        &mut self.shortcut
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppShortcut {
    pub exit: Option<KeyShortcut>,
    pub copy: Option<KeyShortcut>,
    pub paste: Option<KeyShortcut>,
    pub cut: Option<KeyShortcut>,
    // undo, redo
}

impl WithAppShortcut for AppShortcut {
    fn exit_shortcut(&self) -> Option<KeyShortcut> {
        self.exit
    }

    fn with_exit_shortcut(mut self, exit: Option<KeyShortcut>) -> Self {
        self.exit = exit;
        self
    }

    fn copy_shortcut(&self) -> Option<KeyShortcut> {
        self.copy
    }

    fn with_copy_shortcut(mut self, copy: Option<KeyShortcut>) -> Self {
        self.copy = copy;
        self
    }

    fn paste_shortcut(&self) -> Option<KeyShortcut> {
        self.paste
    }

    fn with_paste_shortcut(mut self, paste: Option<KeyShortcut>) -> Self {
        self.paste = paste;
        self
    }

    fn cut_shortcut(&self) -> Option<KeyShortcut> {
        self.cut
    }

    fn with_cut_shortcut(mut self, cut: Option<KeyShortcut>) -> Self {
        self.cut = cut;
        self
    }
}

pub trait WithAppShortcut {
    fn exit_shortcut(&self) -> Option<KeyShortcut>;
    fn with_exit_shortcut(self, exit: Option<KeyShortcut>) -> Self;

    fn copy_shortcut(&self) -> Option<KeyShortcut>;
    fn with_copy_shortcut(self, copy: Option<KeyShortcut>) -> Self;

    fn paste_shortcut(&self) -> Option<KeyShortcut>;
    fn with_paste_shortcut(self, paste: Option<KeyShortcut>) -> Self;

    fn cut_shortcut(&self) -> Option<KeyShortcut>;
    fn with_cut_shortcut(self, cut: Option<KeyShortcut>) -> Self;
}

impl Default for AppShortcut {
    fn default() -> Self {
        Self {
            exit: Some(KeyShortcut::EXIT),
            copy: Some(KeyShortcut::COPY),
            paste: Some(KeyShortcut::PASTE),
            cut: Some(KeyShortcut::CUT),
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum AppControlFlow {
    /// When the current loop iteration finishes, immediately begin a new iteration regardless of
    /// whether or not new events are available to process.
    #[default]
    Poll,

    /// When the current loop iteration finishes, suspend the thread until another event arrives.
    Wait,
}
impl From<AppControlFlow> for ::winit::event_loop::ControlFlow {
    fn from(value: AppControlFlow) -> Self {
        match value {
            AppControlFlow::Poll => ::winit::event_loop::ControlFlow::Poll,
            AppControlFlow::Wait => ::winit::event_loop::ControlFlow::Wait,
        }
    }
}

/// Run the app from an OS pov, but the user need to manually initialize all the other system like the window, the rendering...
pub trait AppRunRaw<CustomEvent = ()>: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError> + Sized + 'static
where
    CustomEvent: AsyncEvent,
{
    fn run_raw<F>(init: F) -> AppResult
    where
        F: FnOnce(AppProxy<CustomEvent>) -> Self,
    {
        Self::run_raw_with_param(init, ___())
    }

    fn run_raw_with_param<F>(init: F, param: EventLoopParam) -> AppResult
    where
        F: FnOnce(AppProxy<CustomEvent>) -> Self,
    {
        crate::app::init_if_needed();

        let event_loop = WinitEventLoop::with_user_event().build().ok_or_void()?;
        event_loop.set_control_flow(param.control_flow.into());
        let proxy = AppProxy::new(event_loop.create_proxy());

        let mut runner = AppRunner {
            event_handler: init(proxy.clone()),
            state: AppState {
                dt: zero(),
                time: Time::since_launch(),
                clipboard: ___(),
                key_modifiers: ___(),
            },
            proxy,
            param,
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            event_loop.run_app(&mut runner).ok_or_void()?;
        }
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::EventLoopExtWebSys;

            event_loop.spawn_app(runner);
        }

        Ok(())
    }
}

impl<S, CustomEvent> AppRunRaw<CustomEvent> for S
where
    S: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError> + Sized + 'static,
    CustomEvent: AsyncEvent,
{
}

struct AppRunner<A, CustomEvent>
where
    A: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    event_handler: A,
    state: AppState,
    proxy: AppProxy<CustomEvent>,
    param: EventLoopParam,
}

impl<A, CustomEvent> AppSendEvent<AppEventAction> for AppRunner<A, CustomEvent>
where
    A: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn send_event(&self, ev: AppEventAction) -> ProxyResult {
        self.proxy.send_event(ev.into())
    }
}

impl<H, CustomEvent> AppRunner<H, CustomEvent>
where
    H: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn event(&mut self, active: &WinitEventLoopActive, ev: impl Into<AppEventCustom<CustomEvent>>) {
        let mut ev = ev.into();

        if let AppEventCustom::Event(platform_event) = &mut ev {
            match platform_event {
                AppEventAction::KeyModifiers(modifier) => {
                    self.state.key_modifiers = *modifier;
                }
                AppEventAction::Key(k) => {
                    let down = k.is_down();
                    match k.code {
                        KeyCode::ShiftLeft => {
                            self.state.key_modifiers.set(KeyModifiers::ShiftLeft, down);
                        }
                        KeyCode::ShiftRight => {
                            self.state.key_modifiers.set(KeyModifiers::ShiftRight, down);
                        }

                        KeyCode::ControlLeft => {
                            self.state.key_modifiers.set(KeyModifiers::ControlLeft, down);
                        }
                        KeyCode::ControlRight => {
                            self.state.key_modifiers.set(KeyModifiers::ControlRight, down);
                        }

                        KeyCode::AltLeft => {
                            self.state.key_modifiers.set(KeyModifiers::AltLeft, down);
                        }
                        KeyCode::AltRight => {
                            self.state.key_modifiers.set(KeyModifiers::AltRight, down);
                        }

                        KeyCode::SuperLeft => {
                            self.state.key_modifiers.set(KeyModifiers::SuperLeft, down);
                        }
                        KeyCode::SuperRight => {
                            self.state.key_modifiers.set(KeyModifiers::SuperRight, down);
                        }
                        _ => {}
                    }
                    k.modifiers = self.state.key_modifiers;
                }
                AppEventAction::WindowClose => {
                    active.exit();
                }
                _ => {}
            }
        }

        let Some(ev) = self.dispatch(active, ev) else {
            return;
        };

        if let AppEventCustom::Event(platform_event) = ev {
            match platform_event {
                AppEventAction::Key(k) => {
                    if k.is_down() && k.is_not_repeated() {
                        if self.param.shortcut.exit.matches(&k) {
                            let _ = self.send_event(AppEventAction::WindowClose);
                        }
                        if self.param.shortcut.copy.matches(&k) {
                            let _ = self.send_event(AppEventAction::ClipboardCopy);
                        }
                        if self.param.shortcut.paste.matches(&k)
                            && let Some(txt) = self.state.get_clipboard()
                        {
                            let _ = self.send_event(AppEventAction::ClipboardPaste(txt));
                        }
                        if self.param.shortcut.cut.matches(&k) {
                            let _ = self.send_event(AppEventAction::ClipboardCut);
                        }
                    }
                }
                AppEventAction::ClipboardPaste(txt) => {
                    let key_event = KeyEvent {
                        code: KeyCode::Unknow(KeyCodeNative::Unknow),
                        state: KeyState::Down,
                        modifiers: self.state.key_modifiers,
                        repeat: ButtonRepeat::NotRepeated,
                        key: Key::Text(txt.clone().into()),
                        location: KeyLocation::Unknow,
                        text: Some(txt.into()),
                    };
                    let _ = self.send_event(AppEventAction::Key(key_event));
                }
                _ => {}
            }
        }
    }

    /// Send the message to the event handler. Return the message if it was not consumed.
    ///
    /// If the event handler fails, the event loop exits.
    fn dispatch(&mut self, active: &WinitEventLoopActive, message: AppEventCustom<CustomEvent>) -> Option<AppEventCustom<CustomEvent>> {
        let event_loop = EventLoop::new(active, &self.proxy);
        match self.event_handler.handle_event(AppEventLoopPlatform::new(message, event_loop)) {
            Ok(unconsumed) => unconsumed.map(|m| m.event),
            Err(err) => {
                error!("event handler failed: {err:?}, exiting the event loop");
                active.exit();
                None
            }
        }
    }
}
impl<H, CustomEvent> ::winit::application::ApplicationHandler<AppEventCustom<CustomEvent>> for AppRunner<H, CustomEvent>
where
    H: for<'a> EventHandler<AppEventLoopPlatform<'a, CustomEvent>, Error = AppError>,
    CustomEvent: AsyncEvent,
{
    fn resumed(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Resume(zero())));
    }

    fn suspended(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Pause(zero())));
    }

    fn exiting(&mut self, active: &WinitEventLoopActive) {
        self.dispatch(active, AppEventCustom::Flow(AppFlow::Exit(zero())));
    }

    fn about_to_wait(&mut self, active: &WinitEventLoopActive) {
        let time = Time::since_launch();
        let dt = time - self.state.time;
        self.state.time = time;

        self.dispatch(active, AppEventCustom::Flow(AppFlow::Update(dt)));
    }

    fn user_event(&mut self, active: &WinitEventLoopActive, event: AppEventCustom<CustomEvent>) {
        self.event(active, event);
    }

    fn device_event(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, device_id: WinitEvent::DeviceId, event: WinitEvent::DeviceEvent) {}

    fn window_event(&mut self, active: &WinitEventLoopActive, window_id: winit::window::WindowId, event: WinitWindowEvent) {
        match event {
            WinitWindowEvent::Moved(pos) => {
                self.event(active, AppEventAction::WindowMove(pos.convert()));
            }
            WinitWindowEvent::Resized(size) => {
                self.event(active, AppEventAction::WindowResize(size.convert()));
            }
            WinitWindowEvent::CloseRequested => {
                self.event(active, AppEventAction::WindowClose);
            }
            WinitWindowEvent::Destroyed => {
                self.event(active, AppEventAction::WindowDestroy);
            }
            WinitWindowEvent::KeyboardInput {
                device_id: _,
                event,
                is_synthetic: _,
            } => {
                self.event(active, AppEventAction::Key(event.into()));
            }
            /*
            // TODO: interesting event to handle:
            winit::event::WindowEvent::DroppedFile(path_buf) => todo!(),
            winit::event::WindowEvent::HoveredFile(path_buf) => todo!(),
            winit::event::WindowEvent::HoveredFileCancelled => todo!(),
            winit::event::WindowEvent::Focused(_) => todo!(),
            winit::event::WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer } => todo!(),
            winit::event::WindowEvent::ThemeChanged(theme) => todo!(),
            winit::event::WindowEvent::Occluded(_) => todo!()
            */
            WinitWindowEvent::RedrawRequested => {
                self.dispatch(active, AppEventCustom::Flow(AppFlow::Draw(zero())));
            }
            WinitWindowEvent::ActivationTokenDone { serial, token } => {}
            WinitWindowEvent::Resized(physical_size) => {}
            WinitWindowEvent::Moved(physical_position) => {}
            WinitWindowEvent::CloseRequested => {}
            WinitWindowEvent::Destroyed => {}
            WinitWindowEvent::DroppedFile(path_buf) => {
                self.event(active, AppEventAction::FileDrop(path_buf));
            }
            WinitWindowEvent::HoveredFile(path_buf) => {
                self.event(active, AppEventAction::FileHover(path_buf));
            }
            WinitWindowEvent::HoveredFileCancelled => {
                self.event(active, AppEventAction::FileHoveredCancel);
            }
            WinitWindowEvent::Focused(focus) => {
                self.event(active, AppEventAction::WindowFocus(focus));
            }
            //WinitWindowEvent::ModifiersChanged(modifiers) => { self.event(active, AppEvent::KeyModifiers(modifiers.into())); },
            WinitWindowEvent::Ime(ime) => {}
            WinitWindowEvent::CursorMoved { device_id, position } => {
                self.event(active, AppEventAction::MouseMove(position.convert()));
            }
            WinitWindowEvent::CursorEntered { device_id } => {
                self.event(active, AppEventAction::MouseFocus(true));
            }
            WinitWindowEvent::CursorLeft { device_id } => {
                self.event(active, AppEventAction::MouseFocus(false));
            }
            WinitWindowEvent::MouseWheel { device_id, delta, phase } => {
                self.event(
                    active,
                    AppEventAction::MouseWheel(MouseWheel {
                        delta: delta.convert(),
                        phase: phase.convert(),
                    }),
                );
            }
            WinitWindowEvent::MouseInput { device_id, state, button } => {
                self.event(
                    active,
                    AppEventAction::MouseClick(MouseClick {
                        button: button.convert(),
                        state: state.convert(),
                    }),
                );
            }
            // macOS and iOS specific
            WinitWindowEvent::PinchGesture { device_id, delta, phase } => {}
            WinitWindowEvent::PanGesture { device_id, delta, phase } => {}
            WinitWindowEvent::DoubleTapGesture { device_id } => {}
            WinitWindowEvent::RotationGesture { device_id, delta, phase } => {}
            WinitWindowEvent::Occluded(_) => {}

            WinitWindowEvent::TouchpadPressure { device_id, pressure, stage } => {}
            WinitWindowEvent::AxisMotion { device_id, axis, value } => {}
            WinitWindowEvent::Touch(touch) => {
                self.event(active, AppEventAction::Touch(touch.convert()));
            }
            WinitWindowEvent::ScaleFactorChanged {
                scale_factor,
                inner_size_writer,
            } => {} // TODO test do somethings about it
            WinitWindowEvent::ThemeChanged(theme) => {
                self.event(active, AppEventAction::Theme(theme.convert()));
            }
            WinitWindowEvent::RedrawRequested => {
                self.event(active, AppFlow::Draw(zero()));
            }
            _ => (),
        }
    }
}
