//! The open and save as dialogs: [`FileDialog`].
use super::*;
#[cfg(all(feature = "dialog", not(target_os = "android")))]
use hexga_async::AsyncSpawn;
use raw_window_handle::{DisplayHandle, HandleError, RawDisplayHandle, RawWindowHandle, WindowHandle};
use std::cell::Cell;

/// Where the files picked on the web are copied into [`Fs`] (in memory): the browser gives their content, not their path.
pub const PICKED_DIR_NAME: &str = ".picked";

/// A file type of a [`FileDialog`]: its name, and the extensions of its files (without the dot).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// What a dialog of [`Native`] shows: its title, the directory and the name of the file it starts with, the types of files
/// it can pick. Everything is optional: the platform chooses.
///
/// ```ignore
/// let dialog = FileDialog::new().with_title("Export the level").with_file_name("level.ron").with_filter("Level", ["ron", "json"]);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FileDialog {
    pub title: Option<String>,
    /// The directory it starts in (not on the web).
    pub dir: Option<PathBuf>,
    /// The name of the file to save (see [`Native::save_file`]).
    pub file_name: Option<String>,
    /// The types of files: the first one is shown by default. None: every file.
    pub filters: Vec<FileFilter>,
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_title<S: Into<String>>(mut self, title: S) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The directory it starts in (not on the web).
    pub fn with_dir<P: Into<PathBuf>>(mut self, dir: P) -> Self {
        self.dir = Some(dir.into());
        self
    }

    /// The name of the file to save (see [`Native::save_file`]).
    pub fn with_file_name<S: Into<String>>(mut self, file_name: S) -> Self {
        self.file_name = Some(file_name.into());
        self
    }

    /// Adds a type of files: its name, and the extensions of its files (without the dot). The first one is shown by default.
    pub fn with_filter<S, E>(mut self, name: S, extensions: E) -> Self
    where
        S: Into<String>,
        E: IntoIterator<Item: Into<String>>,
    {
        self.filters.push(FileFilter { name: name.into(), extensions: extensions.into_iter().map(Into::into).collect() });
        self
    }

    pub(crate) fn open_file(self) -> DialogAnswer<PathBuf> {
        #[cfg(all(feature = "dialog", not(target_os = "android")))]
        return spawn(self.to_rfd().pick_file(), |file| async move { platform::picked(file?).await });
        #[cfg(not(all(feature = "dialog", not(target_os = "android"))))]
        return DialogAnswer::answered(None);
    }

    pub(crate) fn open_files(self) -> DialogAnswer<Vec<PathBuf>> {
        #[cfg(all(feature = "dialog", not(target_os = "android")))]
        return spawn(self.to_rfd().pick_files(), |files| async move {
            let mut paths = Vec::new();
            for file in files? {
                paths.extend(platform::picked(file).await);
            }
            (!paths.is_empty()).then_some(paths)
        });
        #[cfg(not(all(feature = "dialog", not(target_os = "android"))))]
        return DialogAnswer::answered(None);
    }

    pub(crate) fn open_dir(self) -> DialogAnswer<PathBuf> {
        #[cfg(all(feature = "dialog", not(any(target_arch = "wasm32", target_os = "android"))))]
        return spawn(self.to_rfd().pick_folder(), |dir| async move { dir.map(|dir| dir.path().to_path_buf()) });
        #[cfg(not(all(feature = "dialog", not(any(target_arch = "wasm32", target_os = "android")))))]
        return DialogAnswer::answered(None);
    }

    pub(crate) fn save_file(self) -> DialogAnswer<SaveTarget> {
        // The browser downloads it: no dialog.
        #[cfg(target_arch = "wasm32")]
        return DialogAnswer::answered(Some(SaveTarget::new(PathBuf::from(self.file_name.as_deref().unwrap_or("download")))));
        #[cfg(all(feature = "dialog", not(any(target_arch = "wasm32", target_os = "android"))))]
        return spawn(self.to_rfd().save_file(), |file| async move { file.map(|file| SaveTarget::new(file.path().to_path_buf())) });
        #[cfg(all(not(all(feature = "dialog", not(target_os = "android"))), not(target_arch = "wasm32")))]
        return DialogAnswer::answered(None);
    }

    #[cfg(all(feature = "dialog", not(target_os = "android")))]
    fn to_rfd(self) -> rfd::AsyncFileDialog {
        let mut dialog = rfd::AsyncFileDialog::new();
        if let Some(title) = self.title {
            dialog = dialog.set_title(title);
        }
        if let Some(dir) = self.dir {
            dialog = dialog.set_directory(dir);
        }
        if let Some(file_name) = self.file_name {
            dialog = dialog.set_file_name(file_name);
        }
        for filter in self.filters {
            dialog = dialog.add_filter(filter.name, &filter.extensions);
        }
        if let Some(parent) = PARENT.get() {
            dialog = dialog.set_parent(&parent);
        }
        dialog
    }
}

/// Runs the dialog without stopping the app, then `then` on what it gave: the answer.
#[cfg(all(feature = "dialog", not(target_os = "android")))]
fn spawn<D, T, F, A>(dialog: D, then: F) -> DialogAnswer<T>
where
    D: Future + hexga_core::asynchrone::WasmSend + 'static,
    F: FnOnce(D::Output) -> A + hexga_core::asynchrone::WasmSend + 'static,
    A: Future<Output = Option<T>> + hexga_core::asynchrone::WasmSend,
    T: hexga_core::asynchrone::WasmSend + 'static,
{
    let (reply, answer) = DialogAnswer::channel();
    async move { reply.send(then(dialog.await).await) }.spawn();
    answer
}

thread_local! {
    /// The window the dialogs open over (see [`Native::set_dialog_parent`]).
    static PARENT: Cell<Option<Parent>> = const { Cell::new(None) };
}

pub(crate) fn set_parent<W: HasWindowHandle + HasDisplayHandle + ?Sized>(window: &W) {
    let parent = window.window_handle().ok().zip(window.display_handle().ok()).map(|(window, display)| Parent { window: window.as_raw(), display: display.as_raw() });
    PARENT.set(parent);
}

pub(crate) fn clear_parent() {
    PARENT.set(None);
}

/// The handles of the window the dialogs open over, kept until [`Native::clear_dialog_parent`].
#[derive(Clone, Copy)]
struct Parent {
    window: RawWindowHandle,
    display: RawDisplayHandle,
}

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // Safety: the window stays alive while it is the parent (see `Native::set_dialog_parent`).
        Ok(unsafe { WindowHandle::borrow_raw(self.window) })
    }
}

impl HasDisplayHandle for Parent {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        // Safety: like the window.
        Ok(unsafe { DisplayHandle::borrow_raw(self.display) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_is_built_step_by_step() {
        let dialog = FileDialog::new().with_title("Export").with_file_name("level.ron").with_filter("Level", ["ron", "json"]).with_filter("Any", ["*"]);
        assert_eq!(dialog.title.as_deref(), Some("Export"));
        assert_eq!(dialog.file_name.as_deref(), Some("level.ron"));
        assert_eq!(dialog.filters.len(), 2);
        assert_eq!(dialog.filters[0], FileFilter { name: "Level".to_owned(), extensions: vec!["ron".to_owned(), "json".to_owned()] });
    }
}
