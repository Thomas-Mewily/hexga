//! The mouse cursor, for every window: [`CurrentCursor`] changes its size, and its images ([`CursorTheme`]).
//!
//! What is shown for a [`CursorIcon`] is, first found: the image of the theme, the bundled one (see
//! [`EventLoopParam::custom_cursor`](crate::app::EventLoopParam::custom_cursor)), then the cursor of the system.
use super::*;
use hexga_core::singleton::SingletonLazyMutex;
use hexga_encoding::prelude::*;
use hexga_io::{FsSource, traits::Sources};
use std::sync::Weak;
use winit::{
    event_loop::ActiveEventLoop,
    window::{CustomCursor, Window as WinitWindow},
};

/// The smallest size of [`CurrentCursor::set_scale`].
pub const MIN_CURSOR_SCALE: float = 0.5;
/// The biggest size of [`CurrentCursor::set_scale`].
pub const MAX_CURSOR_SCALE: float = 8.0;
/// The most cursors kept: then they are made again.
const MAX_MADE: usize = 512;

/// Images for the cursors, in place of the ones of the engine (see [`CurrentCursor::set_theme`]).
///
/// Its methods are called while the cursor is locked: they must not use [`CurrentCursor`].
pub trait CursorTheme: Send + 'static {
    /// The cursor to show is now this one. `false`: the theme doesn't have it, the one of the engine is shown.
    fn show(&mut self, icon: CursorIcon) -> bool;

    /// The image of the cursor shown, `dt` after the previous call (zero right after [`Self::show`]).
    ///
    /// Return the same [`Arc`] for the same image: the cursor of the system made of it is then reused.
    fn image_after(&mut self, dt: Duration) -> Option<Arc<CursorImage>>;

    /// Whether the image of the cursor shown changes with the time: the event loop then wakes up for it, even with
    /// [`AppControlFlow::Wait`](crate::app::AppControlFlow).
    fn is_animated(&self) -> bool {
        true
    }
}

static CURSORS: SingletonLazyMutex<Cursors> = SingletonLazyMutex::new(Cursors::new);

/// The cursor that the app draws itself (see [`CurrentCursor::set_software`]): its image at the mouse, its center on it.
#[derive(Clone, Debug, PartialEq)]
pub struct SoftwareCursor {
    pub image: Arc<CursorImage>,
    /// How much bigger to draw the image, in pixels of the window.
    pub scale: float,
    /// The image changes with the time: draw again even if nothing else moves.
    pub animated: bool,
}

/// What is shown: a cursor of the system, or one of an image.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    System(CursorIcon),
    Image(usize),
}

struct Cursors {
    /// The bundled cursors used.
    replaced: CursorIconFlags,
    theme: Option<Box<dyn CursorTheme>>,
    /// What `theme` was read from, if it is the one of [`Sources::set_sources`].
    sources: Vec<FsSource>,
    /// Set by the app, in place of the size of the system.
    scale: Option<float>,
    /// Once read.
    system_scale: Option<float>,
    /// The last window that got a cursor.
    window: Weak<WinitWindow>,
    icon: CursorIcon,
    /// The theme has the icon.
    themed: bool,
    /// The icon or the theme changed: the theme has to be told.
    changed: bool,
    bundled: Vec<(CursorIcon, Arc<CursorImage>)>,
    /// The cursors made of images, at `made_scale`. `None`: `winit` refused the image.
    made: Vec<(Arc<CursorImage>, Option<CustomCursor>)>,
    made_scale: float,
    /// The cursors of the system read from their files, at `made_scale`. `None`: it can't be read.
    system: Vec<(winit::window::CursorIcon, Option<system_cursor::SystemCursor>)>,
    /// Since the icon or the theme changed.
    time: Duration,
    /// `None`: to set again on the window.
    shown: Option<Shown>,
    /// Drawn by the app, not by the system.
    software: bool,
    /// Asked by the app (see [`WindowableNative::set_cursor_visible`]).
    visible: bool,
    /// Whether the cursor of the system is hidden on the window. `None`: to set again.
    hidden: Option<bool>,
    /// What the app draws, with `software`.
    drawn: Option<SoftwareCursor>,
}

/// The mouse cursor. Which icon is shown is chosen with [`WindowableNative::set_cursor`].
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CurrentCursor;

impl CurrentCursor {
    /// The size of the cursors wished by the user of the system (the accessibility settings): 1 is the normal one.
    ///
    /// 1 when the system doesn't tell it (web, Android, iOS...). The scaling of the screen is not part of it.
    pub fn system_scale(&self) -> float {
        CURSORS.get_mut().system_scale()
    }

    /// The size of the cursors of the app: the one of [`Self::set_scale`], else [`Self::system_scale`].
    pub fn scale(&self) -> float {
        CURSORS.get_mut().scale()
    }

    /// Sizes the cursors of the app, between [`MIN_CURSOR_SCALE`] and [`MAX_CURSOR_SCALE`] (1 is the normal size).
    /// The setting of the system is not changed.
    ///
    /// On Windows it applies to every cursor. Elsewhere, only to the images of the theme and the bundled ones: the system
    /// draws its own cursors at its own size. On the platforms without custom cursors (Android, iOS) the value is only
    /// kept.
    pub fn set_scale(&mut self, scale: float) -> &mut Self {
        if scale.is_finite() {
            CURSORS.get_mut().scale = Some(scale.clamp(MIN_CURSOR_SCALE, MAX_CURSOR_SCALE));
        }
        self
    }

    /// Back to the size of the system.
    pub fn reset_scale(&mut self) -> &mut Self {
        CURSORS.get_mut().scale = None;
        self
    }

    /// Shows the images of this theme, in place of the ones of [`Sources::set_sources`]. The cursors it doesn't have stay the ones of the
    /// engine.
    pub fn set_theme(&mut self, theme: impl CursorTheme) -> &mut Self {
        CURSORS.get_mut().set_theme(Some(Box::new(theme)));
        self
    }

    /// Back to the cursors of the engine.
    pub fn remove_theme(&mut self) -> &mut Self {
        CURSORS.get_mut().set_theme(None);
        self
    }

    /// The icon of the cursor.
    pub fn icon(&self) -> CursorIcon {
        CURSORS.get_mut().icon
    }

    /// The app draws the cursor in its frames, instead of the system: the cursor of the system is hidden on the window,
    /// and [`Self::software`] gives what to draw (the engine draws it at the end of each frame).
    ///
    /// The cursor of the system is drawn by the screen itself, about a frame before the frame of the app is shown: what
    /// is drawn under the mouse (ex: something dragged) is late on it. Drawn by the app, the cursor is as late, and stays
    /// on it. It looks the same: the image of the theme, the bundled one, or the one of the system (only read on Windows,
    /// elsewhere it is the bundled one).
    ///
    /// Off by default (see [`EventLoopParam::software_cursor`](crate::app::EventLoopParam::software_cursor)).
    pub fn set_software(&mut self, software: bool) -> &mut Self {
        let mut cursors = CURSORS.get_mut();
        if cursors.software != software {
            cursors.software = software;
            cursors.shown = None;
            cursors.hidden = None;
            cursors.drawn = None;
        }
        self
    }

    /// See [`Self::set_software`].
    pub fn is_software(&self) -> bool {
        CURSORS.get_mut().software
    }

    /// The cursor to draw at the mouse, when the app draws it (see [`Self::set_software`]). `None` when the system draws
    /// it, or when it is hidden.
    pub fn software(&self) -> Option<SoftwareCursor> {
        CURSORS.get_mut().drawn.clone()
    }

    /// Shows or hides the cursor on this window (see [`WindowableNative::set_cursor_visible`]).
    pub(crate) fn set_visible(&self, window: &Arc<WinitWindow>, visible: bool) {
        self.attach(window);
        let mut cursors = CURSORS.get_mut();
        cursors.visible = visible;
        cursors.apply_hidden(window);
        if !visible {
            cursors.drawn = None;
        }
    }

    /// The bundled cursors used (see [`EventLoopParam::custom_cursor`](crate::app::EventLoopParam::custom_cursor)).
    pub(crate) fn set_bundled(&self, replaced: CursorIconFlags) {
        let mut cursors = CURSORS.get_mut();
        cursors.replaced = replaced;
        cursors.changed = true;
    }

    /// The window shows the cursor from now on.
    pub(crate) fn attach(&self, window: &Arc<WinitWindow>) {
        let mut cursors = CURSORS.get_mut();
        let window = Arc::downgrade(window);
        if !cursors.window.ptr_eq(&window) {
            cursors.window = window;
            cursors.shown = None;
            cursors.hidden = None;
        }
    }

    /// Shows this cursor on the window, at the next [`Self::update`].
    pub(crate) fn show(&self, window: &Arc<WinitWindow>, cursor: Cursor) {
        self.attach(window);
        let Cursor::Icon(icon) = cursor;
        let mut cursors = CURSORS.get_mut();
        if cursors.icon != icon {
            cursors.icon = icon;
            cursors.changed = true;
        }
    }

    /// Sets the cursor on the window, `dt` after the previous update. Returns whether it is animated.
    pub(crate) fn update(&self, active: &ActiveEventLoop, dt: Duration) -> bool {
        CURSORS.get_mut().update(active, dt)
    }

    /// Reads the size of the system again: the user may have changed it.
    pub(crate) fn refresh(&self) {
        CURSORS.get_mut().system_scale = None;
    }
}

/// The folders of its images: see [`CursorPack`]. Without any, the cursors are the ones of the engine.
impl Sources for CurrentCursor {
    fn sources(&self) -> Vec<FsSource> {
        CURSORS.get_mut().sources.clone()
    }
    fn set_sources<S: Into<FsSource>>(&mut self, sources: impl IntoIterator<Item = S>) {
        let sources: Vec<FsSource> = sources.into_iter().map(Into::into).collect();
        // Read without the lock: a file system can use the cursor.
        let theme: Option<Box<dyn CursorTheme>> = if sources.is_empty() { None } else { Some(Box::new(CursorPacks::load(&sources))) };
        let mut cursors = CURSORS.get_mut();
        cursors.set_theme(theme);
        cursors.sources = sources;
    }
}

impl Cursors {
    fn new() -> Self {
        Self {
            replaced: CursorIconFlags::DEFAULT,
            theme: None,
            sources: Vec::new(),
            scale: None,
            system_scale: None,
            window: Weak::new(),
            icon: CursorIcon::Default,
            themed: false,
            changed: true,
            bundled: Vec::new(),
            made: Vec::new(),
            made_scale: 1.,
            system: Vec::new(),
            time: Duration::default(),
            shown: None,
            software: false,
            visible: true,
            hidden: None,
            drawn: None,
        }
    }

    /// Hides the cursor of the system on the window when the app draws it, or doesn't want it.
    fn apply_hidden(&mut self, window: &WinitWindow) {
        let hidden = self.software || !self.visible;
        if self.hidden != Some(hidden) {
            window.set_cursor_visible(!hidden);
            self.hidden = Some(hidden);
        }
    }

    fn system_scale(&mut self) -> float {
        *self.system_scale.get_or_insert_with(|| cursor_size::system_cursor_scale().unwrap_or(1.))
    }

    fn scale(&mut self) -> float {
        match self.scale {
            Some(scale) => scale,
            None => self.system_scale(),
        }
    }

    fn set_theme(&mut self, theme: Option<Box<dyn CursorTheme>>) {
        self.theme = theme;
        self.sources.clear();
        self.themed = false;
        self.changed = true;
        self.made.clear();
        self.shown = None;
    }

    /// The image to show: `None` for a cursor of the system.
    fn image(&mut self, dt: Duration) -> Option<Arc<CursorImage>> {
        let dt = if std::mem::take(&mut self.changed) {
            let icon = self.icon;
            self.themed = self.theme.as_mut().is_some_and(|theme| theme.show(icon));
            self.time = Duration::default();
            Duration::default()
        } else {
            self.time += dt;
            dt
        };
        let themed = match &mut self.theme {
            Some(theme) if self.themed => theme.image_after(dt),
            _ => None,
        };
        themed.or_else(|| self.bundled_image())
    }

    fn bundled_image(&mut self) -> Option<Arc<CursorImage>> {
        let icon = self.icon;
        if !self.replaced.contains(icon) {
            return None;
        }
        if let Some((_, image)) = self.bundled.iter().find(|(bundled, _)| *bundled == icon) {
            return Some(image.clone());
        }
        let image = Arc::new(CursorImage::load_from_bytes(bundled_cursor::bundled_file(icon)?).ok()?);
        self.bundled.push((icon, image.clone()));
        Some(image)
    }

    /// The bundled image of the icon, even when the system has the cursor: drawn by the app when the one of the system
    /// can't be read.
    fn any_bundled_image(&mut self) -> Option<Arc<CursorImage>> {
        let icon = self.icon;
        if let Some((_, image)) = self.bundled.iter().find(|(bundled, _)| *bundled == icon) {
            return Some(image.clone());
        }
        let image = Arc::new(CursorImage::from_icon(icon)?);
        self.bundled.push((icon, image.clone()));
        Some(image)
    }

    /// The cursor of the system shown for the icon.
    fn system_icon(&self) -> winit::window::CursorIcon {
        // The four arrows, which Windows has.
        if cfg!(windows) && self.icon == CursorIcon::AllResize && self.replaced.contains(self.icon) {
            return winit::window::CursorIcon::AllScroll;
        }
        self.icon.into()
    }

    /// The system draws its cursors at its own size: at another one, their images are read to draw them. `size` is in
    /// pixels. Returns the image, how much to scale it, and whether it is animated.
    fn resized_system_image(&mut self, size: usize) -> Option<(Arc<CursorImage>, float, bool)> {
        if self.scale() == self.system_scale() {
            return None;
        }
        self.system_image(size)
    }

    /// The image of the cursor of the system, read from its file, `size` pixels wide. Returns the image, how much to
    /// scale it, and whether it is animated.
    fn system_image(&mut self, size: usize) -> Option<(Arc<CursorImage>, float, bool)> {
        let icon = self.system_icon();
        let index = match self.system.iter().position(|(loaded, _)| *loaded == icon) {
            Some(index) => index,
            None => {
                self.system.push((icon, system_cursor::load(icon, size)));
                self.system.len() - 1
            }
        };
        let cursor = self.system[index].1.as_ref()?;
        Some((cursor.frame_at(self.time)?, size as float / cursor.size as float, cursor.frames.len() > 1))
    }

    /// The cursor of the system made of this image, `factor` times bigger.
    fn make(&mut self, active: &ActiveEventLoop, image: Arc<CursorImage>, factor: float) -> Option<CustomCursor> {
        if let Some((_, custom)) = self.made.iter().find(|(made, _)| Arc::ptr_eq(made, &image)) {
            return custom.clone();
        }
        if self.made.len() >= MAX_MADE {
            self.made.clear();
        }
        let custom = image.source(factor).map(|source| active.create_custom_cursor(source));
        self.made.push((image, custom.clone()));
        custom
    }

    fn update(&mut self, active: &ActiveEventLoop, dt: Duration) -> bool {
        let Some(window) = self.window.upgrade() else {
            return false;
        };
        self.apply_hidden(&window);
        // On macOS and on the web, the size of a cursor of the system is already in logical pixels. The app draws in
        // pixels.
        let screen_scale = if !self.software && cfg!(any(target_os = "macos", target_arch = "wasm32")) { 1. } else { window.scale_factor() as float };
        let scale = screen_scale * self.scale();
        if scale != self.made_scale {
            self.made.clear();
            self.system.clear();
            self.made_scale = scale;
            self.shown = None;
        }

        let image = self.image(dt);
        let mut animated = self.themed && self.theme.as_ref().is_some_and(|theme| theme.is_animated());
        let size = (cursor_image::NORMAL_SIZE as float * scale).round() as usize;
        // With how much to scale it.
        let image = match image {
            Some(image) => Some((image, scale)),
            None if self.software => match self.system_image(size) {
                Some((image, factor, moving)) => {
                    animated |= moving;
                    Some((image, factor))
                }
                None => self.any_bundled_image().map(|image| (image, scale)),
            },
            None => self.resized_system_image(size).map(|(image, factor, moving)| {
                animated |= moving;
                (image, factor)
            }),
        };

        if self.software {
            self.drawn = image.filter(|_| self.visible).map(|(image, scale)| SoftwareCursor { image, scale, animated });
            // Set again if the system draws it later.
            self.shown = None;
            return animated;
        }

        let shown = match &image {
            Some((image, _)) => Shown::Image(Arc::as_ptr(image) as usize),
            None => Shown::System(self.icon),
        };
        if self.shown != Some(shown) {
            let custom = image.and_then(|(image, factor)| self.make(active, image, factor));
            window.set_cursor(custom.map_or_else(|| winit::window::Cursor::Icon(self.system_icon()), winit::window::Cursor::Custom));
            self.shown = Some(shown);
        }
        animated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_image::{color::RgbaU8, image::Image};
    use hexga_spatial::prelude::IGrid;

    /// Only has a pointer.
    struct PointerOnly(Arc<CursorImage>);
    impl CursorTheme for PointerOnly {
        fn show(&mut self, icon: CursorIcon) -> bool {
            icon == CursorIcon::Pointer
        }
        fn image_after(&mut self, _dt: Duration) -> Option<Arc<CursorImage>> {
            Some(self.0.clone())
        }
    }

    fn shown(cursors: &mut Cursors, icon: CursorIcon) -> Option<Arc<CursorImage>> {
        cursors.icon = icon;
        cursors.changed = true;
        cursors.image(Duration::default())
    }

    #[test]
    fn the_theme_then_the_bundled_cursor_then_the_system_one() {
        let image = Arc::new(CursorImage { image: Image::from_fn(vec2i(1, 1), |_: Vec2i| RgbaU8::new(1, 2, 3, 4)), center: vec2i(0, 0) });
        let mut cursors = Cursors::new();
        cursors.set_theme(Some(Box::new(PointerOnly(image.clone()))));

        assert!(Arc::ptr_eq(&shown(&mut cursors, CursorIcon::Pointer).unwrap(), &image));
        let bundled = shown(&mut cursors, CursorIcon::PanNorth).unwrap();
        // Decoded once.
        assert!(Arc::ptr_eq(&shown(&mut cursors, CursorIcon::PanNorth).unwrap(), &bundled));
        assert!(shown(&mut cursors, CursorIcon::Default).is_none());

        cursors.replaced = CursorIconFlags::EMPTY;
        assert!(shown(&mut cursors, CursorIcon::PanNorth).is_none());
        cursors.set_theme(None);
        assert!(shown(&mut cursors, CursorIcon::Pointer).is_none());
    }

    #[test]
    fn the_app_has_an_image_to_draw_for_every_cursor() {
        let mut cursors = Cursors::new();
        for icon in CursorIcon::ALL {
            cursors.icon = icon;
            let bundled = cursors.any_bundled_image().unwrap_or_else(|| panic!("{icon}"));
            // Decoded once, and the same as the one that replaces a missing cursor.
            assert!(Arc::ptr_eq(&cursors.any_bundled_image().unwrap(), &bundled), "{icon}");
            if let Some(replacing) = cursors.bundled_image() {
                assert!(Arc::ptr_eq(&replacing, &bundled), "{icon}");
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_app_draws_the_cursor_of_the_system_at_its_size() {
        let mut cursors = Cursors::new();
        cursors.system_scale = Some(1.);
        // Read even at the size of the system, unlike for the system to show it.
        let (image, factor, _) = cursors.system_image(32).unwrap();
        assert!(image.image.width() as float * factor >= 32.);
    }

    #[cfg(windows)]
    #[test]
    fn the_system_cursors_are_read_only_at_another_size() {
        let mut cursors = Cursors::new();
        cursors.system_scale = Some(1.);
        assert!(cursors.resized_system_image(32).is_none());

        cursors.scale = Some(2.);
        // Every icon, as the bundled ones can be disabled.
        for icon in CursorIcon::ALL {
            cursors.icon = icon;
            let (image, factor, _) = cursors.resized_system_image(64).unwrap_or_else(|| panic!("{icon}"));
            assert!(image.source(factor).is_some(), "{icon}");
        }
    }

    #[test]
    fn the_size_is_the_one_of_the_system_unless_set() {
        let system = CurrentCursor.system_scale();
        assert!(system > 0.);
        assert_eq!(CurrentCursor.scale(), system);
        assert_eq!(CurrentCursor.set_scale(2.).scale(), 2.);
        assert_eq!(CurrentCursor.set_scale(float::NAN).scale(), 2.);
        assert_eq!(CurrentCursor.set_scale(100.).scale(), MAX_CURSOR_SCALE);
        assert_eq!(CurrentCursor.set_scale(0.).scale(), MIN_CURSOR_SCALE);
        assert_eq!(CurrentCursor.reset_scale().scale(), system);
        assert_eq!(CurrentCursor.system_scale(), system);
    }
}
