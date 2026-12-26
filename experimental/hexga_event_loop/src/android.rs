//! How the app starts on Android: the system gives an [`AndroidApp`] to its entry point (`android_main`), and the event loop
//! needs it.
use super::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use winit::platform::android::activity::WindowManagerFlags;

pub use winit::platform::android::activity::AndroidApp;

/// The app given by the system.
static APP: Mutex<Option<AndroidApp>> = Mutex::new(None);
/// What the app asked for, and what the system was told: see [`Android::apply`].
static FULLSCREEN: AtomicBool = AtomicBool::new(false);
static FULLSCREEN_APPLIED: AtomicBool = AtomicBool::new(false);

singleton_zst!(
    /// The Android app: `#[hexga_engine::main]` sets it up. Only to do for an app with its own entry point:
    ///
    /// ```ignore
    /// #[unsafe(no_mangle)]
    /// fn android_main(app: AndroidApp) {
    ///     Android.init(app);
    ///     my_main();
    /// }
    /// ```
    pub struct Android;
);

impl Android {
    /// Before the event loop. The current directory becomes the one of the files of the app (it starts in `/`, that can't be
    /// written).
    pub fn init(self, app: AndroidApp) {
        if let Some(dir) = app.internal_data_path()
            && let Err(error) = std::env::set_current_dir(&dir)
        {
            eprintln!("Can't use the directory of the app {}: {error}", dir.display());
        }
        *APP.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(app);
    }

    /// The app given to [`Self::init`].
    pub fn app(self) -> Option<AndroidApp> {
        APP.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    pub(crate) fn is_fullscreen(self) -> bool {
        FULLSCREEN.load(Ordering::Relaxed)
    }
    /// winit can't do it on Android. Done by [`Self::apply`], just after the current events.
    pub(crate) fn set_fullscreen(self, fullscreen: bool) {
        FULLSCREEN.store(fullscreen, Ordering::Relaxed);
    }

    /// Between two turns of the event loop: `set_window_flags` waits for the end of the current one, so the app would be frozen
    /// forever if it was called from an event.
    pub(crate) fn apply(self) {
        let fullscreen = self.is_fullscreen();
        if FULLSCREEN_APPLIED.swap(fullscreen, Ordering::Relaxed) != fullscreen
            && let Some(app) = self.app()
        {
            let (none, flag) = (WindowManagerFlags::empty(), WindowManagerFlags::FULLSCREEN);
            let (add, remove) = if fullscreen { (flag, none) } else { (none, flag) };
            app.set_window_flags(add, remove);
        }
    }
}
