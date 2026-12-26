//! [`Locale`]: the locales used, and their translations.
use super::*;

/// The directories in a directory, at most: a link to a parent directory would never end.
const MAX_DEPTH: usize = 16;

/// Where the files are: a path, and its file system.
#[derive(Clone, PartialEq)]
struct Source {
    path: PathBuf,
    fs: CurrentWorkingDirectory,
}
impl Source {
    /// All its files.
    fn files(&self) -> Vec<PathBuf> {
        fn visit(path: PathBuf, depth: usize, files: &mut Vec<PathBuf>) {
            let Ok(metadata) = Fs.metadata_at(&path) else { return };
            if !metadata.file_type().is_dir() {
                files.push(path);
            } else if depth > 0
                && let Ok(content) = Fs.read_dir_at(&path)
            {
                content.filter_map(Result::ok).for_each(|path| visit(path, depth - 1, files));
            }
        }
        let mut files = Vec::new();
        Fs.scope_fn_with(self.fs.clone(), |_| visit(self.path.clone(), MAX_DEPTH, &mut files));
        // The same order on every platform.
        files.sort();
        files
    }
}

/// The locale of the translations in a file: `fr-CH` for `fr-CH.ron` and `menu.fr-CH.json`.
fn tag_of(path: &Path) -> Option<&str> {
    let extension = path.extension()?.to_str()?;
    if !AnyFormat::ALL.iter().any(|format| format.extension() == extension) {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    Some(stem.rsplit('.').next().unwrap_or(stem))
}

/// What is read when the locales change.
struct Loaded {
    /// For each locale, where to look for a text: the most precise first.
    files: Vec<Vec<Asset<Translations>>>,
    /// The same for [`LocaleID::DEFAULT`], when no locale has the text.
    fallback: Vec<Asset<Translations>>,
    /// Of each locale.
    formats: Vec<Arc<LocaleFormat>>,
}
impl Loaded {
    fn new(locales: &Locales, sources: &[Source]) -> Self {
        let sources: Vec<(&Source, Vec<PathBuf>)> = sources.iter().map(|source| (source, source.files())).collect();
        let files_of = |id: LocaleID| {
            let mut found = Vec::new();
            for tag in id.fallbacks().map(|id| id.to_string()) {
                // The last source first: a mod is over the app.
                for (source, files) in sources.iter().rev() {
                    for path in files.iter().rev().filter(|path| tag_of(path).is_some_and(|name| name.replace('_', "-").eq_ignore_ascii_case(&tag))) {
                        match Asset::<Translations>::load_in(path, source.fs.clone()) {
                            Ok(file) => found.push(file),
                            Err(error) => warn!("can't read the translations of {}: {error:?}", path.display()),
                        }
                    }
                }
                found.extend(builtin(&tag));
            }
            found
        };
        let files: Vec<_> = locales.iter().map(|id| files_of(*id)).collect();
        let fallback = files_of(LocaleID::DEFAULT);
        let formats = locales.iter().zip(&files).map(|(id, files)| Arc::new(LocaleFormat::new(*id, |key| texts(files.iter().chain(&fallback), key)))).collect();
        Self { files, fallback, formats }
    }
}
/// The texts of `key`, in the order of the files.
fn texts<'a>(files: impl Iterator<Item = &'a Asset<Translations>>, key: &str) -> impl Iterator<Item = Arc<str>> {
    files.filter_map(move |file| Get::get(&*file.value(), key).cloned())
}

struct LocaleState {
    locales: Locales,
    sources: Vec<Source>,
    loaded: Arc<Loaded>,
}
impl Default for LocaleState {
    fn default() -> Self {
        let locales = LocaleID::system().into();
        Self { loaded: Arc::new(Loaded::new(&locales, &[])), locales, sources: Vec::new() }
    }
}

static LOCALE: SingletonLazyMutex<LocaleState> = SingletonLazyMutex::new(LocaleState::default);

singleton_zst!(
    /// The locales of the whole program: the language of the system, unless others are set. It gives the translations, and
    /// writes the dates and the numbers.
    ///
    /// ```ignore
    /// // Every `fr.ron`, `menu.fr.ron`, `items/sword.fr.json`... in these directories. A mod is over the app.
    /// Locale.set_sources(["assets", "mods/castle"]);
    /// // In French, and what isn't translated in Japanese.
    /// Locale.set_locales(["fr-FR", "ja"]);
    ///
    /// ui.ui_button(Locale.translate("menu.play"));
    /// ui.ui_text(Locale.format().date_long(Calendar.now().date));
    /// ```
    pub struct Locale;
);

impl Locale {
    /// The locales used, the preferred one first.
    pub fn locales(self) -> Locales {
        LOCALE.get_mut().locales.clone()
    }
    /// The preferred locale: the one of [`Self::format`].
    pub fn primary(self) -> LocaleID {
        LOCALE.get_mut().locales.primary()
    }
    /// Uses these locales (`"fr-FR"`, `["fr-FR", "ja"]`...), and reads their translations.
    pub fn set_locales(self, locales: impl Into<Locales>) {
        let locales = locales.into();
        self.reload(|state| state.locales = locales);
    }

    /// Where the translations are.
    pub fn sources(self) -> Vec<PathBuf> {
        LOCALE.get_mut().sources.iter().map(|source| source.path.clone()).collect()
    }
    /// Looks for the translations in these directories (or files) of the current [`Fs`], and in the directories inside them.
    ///
    /// The name of a file ends with its locale: `fr.ron`, `menu.fr-CH.json`. Where it is doesn't change its keys, so they can be
    /// split and moved freely. The same key in many files of a locale: the last source is used.
    pub fn set_sources<P: Into<PathBuf>>(self, paths: impl IntoIterator<Item = P>) {
        let fs = Fs.current();
        let sources = paths.into_iter().map(|path| Source { path: path.into(), fs: fs.clone() }).collect();
        self.reload(|state| state.sources = sources);
    }
    /// Also looks for the translations there, before the other sources (see [`Self::set_sources`]): ex: a mod.
    pub fn add_source(self, path: impl Into<PathBuf>) {
        let source = Source { path: path.into(), fs: Fs.current() };
        self.reload(|state| {
            state.sources.retain(|other| *other != source);
            state.sources.push(source);
        });
    }

    fn reload(self, change: impl FnOnce(&mut LocaleState)) {
        let (locales, sources) = {
            let mut state = LOCALE.get_mut();
            change(&mut state);
            (state.locales.clone(), state.sources.clone())
        };
        // Without the lock: a file system can use the locale. The old files are still held, so they aren't read again.
        let loaded = Arc::new(Loaded::new(&locales, &sources));
        let old = std::mem::replace(&mut LOCALE.get_mut().loaded, loaded);
        drop(old);
    }
    fn loaded(self) -> Arc<Loaded> {
        LOCALE.get_mut().loaded.clone()
    }

    /// The text of `key` in the first locale that has it (else in English), `"TODO"` if there is none.
    pub fn translate(self, key: &str) -> Arc<str> {
        static TODO: LazyLock<Arc<str>> = LazyLock::new(|| "TODO".into());
        self.get_translation(key).unwrap_or_else(|| TODO.clone())
    }
    /// The text of `key` in the first locale that has it (else in English), `None` if there is none.
    pub fn get_translation(self, key: &str) -> Option<Arc<str>> {
        let loaded = self.loaded();
        texts(loaded.files.iter().flatten().chain(&loaded.fallback), key).next()
    }
    /// The text of `key` in each of the locales that has it, in their order: to show many languages at once.
    pub fn translations(self, key: &str) -> Vec<(LocaleID, Arc<str>)> {
        let loaded = self.loaded();
        loaded.formats.iter().zip(&loaded.files).filter_map(|(format, files)| Some((format.id, texts(files.iter(), key).next()?))).collect()
    }

    /// How the preferred locale writes the dates and the numbers, its direction and its keyboard.
    pub fn format(self) -> Arc<LocaleFormat> {
        self.loaded().formats[0].clone()
    }
    /// As [`Self::format`], for each of the locales.
    pub fn formats(self) -> Vec<Arc<LocaleFormat>> {
        self.loaded().formats.clone()
    }
}

/// Reads all the files again, and finds the new ones.
impl HotReload for Locale {
    type Ok = ();
    type Error = Vec<FileError>;
    fn try_hot_reload(&mut self) -> Result<Self::Ok, Self::Error> {
        let old = self.loaded();
        let mut errors = Vec::new();
        for file in old.files.iter().flatten().chain(&old.fallback) {
            if let Err(error) = file.clone_handle().try_hot_reload() {
                errors.push((file.get_path(), error));
            }
        }
        self.reload(|_| {});
        // A removed file isn't an error: it is no longer found.
        let new = self.loaded();
        errors.retain(|(path, _)| new.files.iter().flatten().chain(&new.fallback).any(|file| file.get_path() == *path));
        let errors: Vec<_> = errors.into_iter().map(|(_, error)| error).collect();
        if errors.is_empty() { Ok(()) } else { Err(errors) }
    }
}
