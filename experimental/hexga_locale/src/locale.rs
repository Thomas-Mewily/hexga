//! [`Locale`]: the locales used, and their translations.
use super::*;

/// The directories in a directory, at most: a link to a parent directory would never end.
const MAX_DEPTH: usize = 16;

/// All the files of a source.
fn files_in(source: &FsSource) -> Vec<PathBuf> {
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
    source.read(|path| visit(path.to_path_buf(), MAX_DEPTH, &mut files));
    // The same order on every platform.
    files.sort();
    files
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
    fn new(locales: &Locales, sources: &[FsSource]) -> Self {
        let sources: Vec<(&FsSource, Vec<PathBuf>)> = sources.iter().map(|source| (source, files_in(source))).collect();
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

/// Whether the language of a text is written next to it, when many locales are used at once (see [`Locale::translations`]). With a single
/// one there is nothing to tell apart: it isn't written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocaleLabel {
    /// `Épée`
    Never,
    /// Only the language, without the region: `Épée (fr)`. The whole locale if another one has the same language.
    #[default]
    Language,
    /// The whole locale: `Épée (fr-FR)`.
    Always,
}

/// A text in one of the locales: see [`Locale::translations`]. Written with its label: `Épée (fr)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub id: LocaleID,
    pub text: Arc<str>,
    /// The language to show next to it, if any: see [`Locale::label_of`].
    pub label: Option<String>,
}
impl Display for Translation {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match &self.label {
            Some(label) => write!(f, "{} ({label})", self.text),
            None => f.write_str(&self.text),
        }
    }
}

struct LocaleState {
    locales: Locales,
    sources: Vec<FsSource>,
    label: LocaleLabel,
    loaded: Arc<Loaded>,
}
impl Default for LocaleState {
    fn default() -> Self {
        let locales = LocaleID::system().into();
        Self { loaded: Arc::new(Loaded::new(&locales, &[])), locales, sources: Vec::new(), label: LocaleLabel::default() }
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
        self.try_translate(key).unwrap_or_else(|| TODO.clone())
    }
    /// The text of `key` in the first locale that has it (else in English), `None` if there is none.
    pub fn try_translate(self, key: &str) -> Option<Arc<str>> {
        let loaded = self.loaded();
        texts(loaded.files.iter().flatten().chain(&loaded.fallback), key).next()
    }
    /// The text of `key` in each of the locales that has it, in their order: to show many languages at once.
    ///
    /// Each one is written with its language, if [`Self::label`] wants it: `Épée (fr)`.
    pub fn translations(self, key: &str) -> Vec<Translation> {
        let loaded = self.loaded();
        let text = |files: &Vec<Asset<Translations>>| texts(files.iter(), key).next();
        loaded.formats.iter().zip(&loaded.files).filter_map(|(format, files)| Some(Translation { id: format.id, text: text(files)?, label: self.label_of(format.id) })).collect()
    }

    /// How the language of a text is shown when many of them are used.
    pub fn label(self) -> LocaleLabel {
        LOCALE.get_mut().label
    }
    /// See [`LocaleLabel`]. Not read from a file: to be kept in the settings of the app, with its locales.
    pub fn set_label(self, label: LocaleLabel) {
        LOCALE.get_mut().label = label;
    }
    /// What to write next to a text in this locale: `fr`, `fr-FR`... `None` when its language doesn't have to be shown: with
    /// [`LocaleLabel::Never`], or when a single locale is used.
    pub fn label_of(self, id: LocaleID) -> Option<String> {
        let state = LOCALE.get_mut();
        if state.locales.len() < 2 {
            return None;
        }
        match state.label {
            LocaleLabel::Never => None,
            // Two locales of the same language (`fr-FR` and `fr-CH`) wouldn't be told apart.
            LocaleLabel::Language if state.locales.iter().any(|other| *other != id && other.language() == id.language()) => Some(id.to_string()),
            LocaleLabel::Language => Some(id.language().to_owned()),
            LocaleLabel::Always => Some(id.to_string()),
        }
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

/// Where the translations are: directories (with the ones inside them) or files.
///
/// The name of a file ends with its locale: `fr.ron`, `menu.fr-CH.json`. Where it is doesn't change its keys, so they can be split and
/// moved freely. The same key in many files of a locale: the last source is used.
impl Sources for Locale {
    fn sources(&self) -> Vec<FsSource> {
        LOCALE.get_mut().sources.clone()
    }
    fn set_sources<S: Into<FsSource>>(&mut self, sources: impl IntoIterator<Item = S>) {
        let sources = sources.into_iter().map(Into::into).collect();
        self.reload(|state| state.sources = sources);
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
