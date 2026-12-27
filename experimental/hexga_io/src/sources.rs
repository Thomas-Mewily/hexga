//! [`Sources`]: where something is read from, the last place over the others.
use super::*;

/// A path, and the file system it is in: a directory or a file read by [`Sources`].
///
/// Made from a path, in the current [`Fs`].
#[derive(Clone, Debug, PartialEq)]
pub struct FsSource {
    pub path: PathBuf,
    pub fs: CurrentWorkingDirectory,
}
impl FsSource {
    pub fn new(path: impl Into<PathBuf>, fs: CurrentWorkingDirectory) -> Self {
        Self { path: path.into(), fs }
    }
    /// Calls `f` with the path, its file system being the current [`Fs`].
    pub fn read<O>(&self, f: impl FnOnce(&Path) -> O) -> O {
        Fs.scope_fn_with(self.fs.clone_handle(), |_| f(&self.path))
    }
}
impl<P: Into<PathBuf>> From<P> for FsSource {
    fn from(path: P) -> Self {
        Self::new(path, Fs.current())
    }
}

/// Reads its data in some directories or files, chosen by the app, a mod, the user...: the translations of the locale, the images of the
/// cursor, the style of the ui.
///
/// The last source is over the others, and what it doesn't have comes from the ones before it: a mod only has what it changes.
/// Something that can't be read is skipped with a warning.
///
/// ```ignore
/// Locale.set_sources(["assets", "mods/castle"]);
/// CurrentCursor.set_sources(["assets/cursors", "mods/castle/cursors"]);
/// UiDesign.set_sources(["assets/ui/layouts.ron", "mods/castle/theme.ron"]);
/// ```
pub trait Sources {
    /// The first ones are under the others.
    fn sources(&self) -> Vec<FsSource>;
    /// Reads these ones, and no longer the previous ones.
    fn set_sources<S: Into<FsSource>>(&mut self, sources: impl IntoIterator<Item = S>);
    /// One more, over the others.
    fn add_source(&mut self, source: impl Into<FsSource>) {
        let source = source.into();
        let mut sources = self.sources();
        sources.retain(|other| *other != source);
        sources.push(source);
        self.set_sources(sources);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Kept(Vec<FsSource>);
    impl Sources for Kept {
        fn sources(&self) -> Vec<FsSource> {
            self.0.clone()
        }
        fn set_sources<S: Into<FsSource>>(&mut self, sources: impl IntoIterator<Item = S>) {
            self.0 = sources.into_iter().map(Into::into).collect();
        }
    }

    #[test]
    fn a_source_added_again_goes_over_the_others_and_keeps_its_file_system() {
        let mut kept = Kept::default();
        kept.set_sources(["app", "mod"]);
        kept.add_source("app");
        assert_eq!(kept.sources(), [FsSource::from("mod"), FsSource::from("app")]);

        // The same path in another file system is another source.
        Fs.scope_fn_with(FileSystem::new(FsMemory::default()), |_| {
            Fs.write_bytes_at("app", b"in memory").unwrap();
            kept.add_source("app");
        });
        assert_eq!(kept.sources().len(), 3);
        assert_eq!(kept.sources()[2].read(|path| Fs.read_bytes_at(path).unwrap().into_owned()), b"in memory");
    }
}
