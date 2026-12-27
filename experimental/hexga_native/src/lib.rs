#![doc = include_str!("../README.md")]
use hexga_core::prelude::*;
use hexga_encoding::prelude::*;
use hexga_image::prelude::*;
use hexga_io::prelude::*;
use std::borrow::Cow;
use std::path::{Path, PathBuf};

mod answer;
pub use answer::*;

mod dialog;
pub use dialog::*;

mod save_target;
pub use save_target::*;

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
#[cfg(not(target_arch = "wasm32"))]
use desktop as platform;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as platform;

singleton_zst!(
    /// What the platform does for the app outside of its window: open a file or a link in another app, the open / save as
    /// dialogs, the downloads, the clipboard. Also on the web.
    ///
    /// ```ignore
    /// Native.open_url("https://github.com/Thomas-Mewily/hexga")?;
    /// Native.open("asset/rock.png")?;                              // in the image viewer
    /// Native.download("scores.txt")?.write(b"1. you: 9000".to_vec())?;
    /// Native.set_clipboard("https://example.com")?;
    /// let mut open = Native.open_file(FileDialog::new().with_filter("Image", ["png", "jpg"]));
    /// // Each frame:
    /// if let Some(path) = open.take() { /* ... */ }
    /// ```
    pub struct Native;
);

impl Native {
    /// Opens the file with the app the platform uses for it (an image in the image viewer, a page in the browser...), or the
    /// directory in the file explorer. Returns once it is asked to the platform: the app opens later, beside this one.
    ///
    /// A relative path is the one [`Fs`] reads (from its current directory, with the missing extension added), an absolute
    /// one is used as it is (a picked file, a download...).
    ///
    /// On the web: the file of [`Fs`] (in memory) opens in a new tab, if the browser shows its type (an image, a text, a pdf...),
    /// else it is downloaded. The browser can block the new tab if it is not opened right after a click or a key.
    pub fn open<P: AsRef<Path>>(self, path: P) -> IoResult {
        platform::open(path.as_ref())
    }

    /// Opens the link in the web browser. On the web: in a new tab (the browser can block it if it is not opened right after a
    /// click or a key).
    pub fn open_url<U: AsRef<str>>(self, url: U) -> IoResult {
        platform::open_url(url.as_ref())
    }

    /// Shows the file in the file explorer, selected (on Linux: opens its directory). The path is like the one of [`Self::open`].
    ///
    /// Unsupported on the web: there is no file explorer.
    pub fn reveal<P: AsRef<Path>>(self, path: P) -> IoResult {
        platform::reveal(path.as_ref())
    }

    /// The download folder of the user. `None` on the web (the browser chooses it), or if the platform has none.
    pub fn download_dir(self) -> Option<PathBuf> {
        platform::download_dir()
    }

    /// The language of the user and its region: a tag like `fr-FR`, `en-US` or `de-CH`. `None` if the platform doesn't say.
    ///
    /// From the settings of the system on Windows and macOS, else from the variables `LC_ALL`, `LC_MESSAGES` or `LANG`
    /// (`fr_FR.UTF-8` is `fr-FR`), and from the browser on the web.
    pub fn locale(self) -> Option<String> {
        platform::locale()
    }

    /// The text in the clipboard of the platform. `None` if it has no text (it is empty, an image...), or if it can't be read.
    ///
    /// Always `None` on the web: the browser only gives it later, once the user allows it.
    pub fn get_clipboard(self) -> Option<String> {
        platform::get_clipboard()
    }

    /// Puts the text in the clipboard of the platform, instead of what it had.
    ///
    /// On Linux, the app gives the text itself when another one pastes it: it is lost when the thread that called this ends
    /// (unless the desktop keeps it). Call it from the main thread.
    ///
    /// On the web: the browser copies it a bit later, and can refuse it if it is not asked right after a click or a key.
    pub fn set_clipboard<T: Into<String>>(self, text: T) -> IoResult {
        platform::set_clipboard(text.into())
    }

    /// The image in the clipboard of the platform: a screenshot, a picture copied in another app... `None` if it has no image, or
    /// if it can't be read.
    ///
    /// Always `None` on the web (the browser only gives it later, once the user allows it) and on Android.
    pub fn get_clipboard_image(self) -> Option<Image> {
        platform::get_clipboard_image()
    }

    /// Puts the image in the clipboard of the platform, instead of what it had: to paste it in another app. Like
    /// [`Self::set_clipboard`], also on the web (as a png).
    ///
    /// Unsupported on Android.
    pub fn set_clipboard_image(self, image: &Image) -> IoResult {
        platform::set_clipboard_image(image)
    }

    /// Where to save a file named `name` in the download folder of the user, without asking: there, or with an increment if
    /// a file already has this name (`scores_1.txt`...). Write it with [`SaveTarget::write`] or [`SaveTarget::save`].
    ///
    /// On the web: the browser downloads the file when it is written (where it chooses, or it asks, depending on its settings).
    ///
    /// Fails if `name` is not a file name (a path, `..`...), or if there is no download folder.
    pub fn download<N: AsRef<Path>>(self, name: N) -> IoResult<SaveTarget> {
        let path = name.as_ref();
        let Some(name) = path.file_name().filter(|name| Path::new(name) == path) else {
            return Err(IoError::new_with_path(IoErrorKind::InvalidInput, "Not a file name", path));
        };
        platform::download(Path::new(name)).map(SaveTarget::new)
    }

    /// The dialog of the platform to pick a file. It doesn't stop the app: the path comes later in the answer (see
    /// [`DialogAnswer`]), nothing if the dialog is cancelled.
    ///
    /// The path is one that [`Fs`] reads: on the web, the file is copied into it, in [`PICKED_DIR_NAME`] (replacing the one
    /// picked before with the same name). On the web, the browser asks the user to click first if the dialog is not opened
    /// right after a click or a key.
    ///
    /// Without the `dialog` feature, it answers nothing.
    pub fn open_file(self, dialog: FileDialog) -> DialogAnswer<PathBuf> {
        dialog.open_file()
    }

    /// Like [`Self::open_file`], to pick several files. Nothing if the dialog is cancelled.
    pub fn open_files(self, dialog: FileDialog) -> DialogAnswer<Vec<PathBuf>> {
        dialog.open_files()
    }

    /// Like [`Self::open_file`], to pick a directory. Nothing on the web (the browser can't give one), or if the dialog is
    /// cancelled.
    pub fn open_dir(self, dialog: FileDialog) -> DialogAnswer<PathBuf> {
        dialog.open_dir()
    }

    /// The save as dialog of the platform: where to save a file (its name is [`FileDialog::with_file_name`]). It doesn't stop
    /// the app: the [`SaveTarget`] comes later in the answer (see [`DialogAnswer`]), nothing if the dialog is cancelled. Then
    /// write it with [`SaveTarget::write`] or [`SaveTarget::save`].
    ///
    /// On the web, there is no dialog: it answers right away, with the name of the file, and the browser downloads it when it
    /// is written (like [`Self::download`]).
    ///
    /// Without the `dialog` feature, it answers nothing (except on the web).
    pub fn save_file(self, dialog: FileDialog) -> DialogAnswer<SaveTarget> {
        dialog.save_file()
    }

    /// The window the dialogs open over: it can't be used while one is open. Kept for the current thread, until
    /// [`Self::clear_dialog_parent`].
    ///
    /// The engine sets it to its window.
    ///
    /// # Safety of the window
    ///
    /// The window must stay alive while it is the parent: call [`Self::clear_dialog_parent`] before destroying it.
    pub fn set_dialog_parent<W: HasWindowHandle + HasDisplayHandle + ?Sized>(self, window: &W) {
        dialog::set_parent(window);
    }

    /// The dialogs don't open over a window anymore (see [`Self::set_dialog_parent`]).
    pub fn clear_dialog_parent(self) {
        dialog::clear_parent();
    }

    /// Called each time a dialog answers, from any thread: to draw a new frame, so that the app sees the answer even if it
    /// draws only when something happens.
    ///
    /// The engine sets it.
    pub fn set_on_answer(self, on_answer: Option<fn()>) {
        answer::set_on_answer(on_answer);
    }
}

pub use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

pub mod prelude {
    pub use super::{DialogAnswer, FileDialog, Native, SaveTarget};
}
