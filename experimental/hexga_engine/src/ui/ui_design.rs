//! Named UI presentation, file persistence, and the live design editor.
use super::*;
use hexga::encoding::traits::{FromJson, FromRon, ToJson, ToRon};
use hexga::io::{CurrentWorkingDirectory, FileSystemFreePath, FileSystemRead, FileSystemWrite, Fs, FsSource, PathCommon, PathConfig, Sources, traits::ScopeWith};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The editable, resolved document. The catalog references reusable single-theme
/// files; `themes` contains their contents, in catalog order.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UiDesignDocument {
    pub catalog: UiLayoutFiles,
    pub themes: Vec<UiLayoutTheme<UiDrawTheme>>,
}
impl UiDesignDocument {
    pub fn validate(&self) -> Result<(), String> {
        self.catalog.validate()?;
        if self.themes.len() != self.catalog.themes.len() {
            return Err("The number of theme models must match the catalog's theme files".into());
        }
        Ok(())
    }
}

mod editor;
use editor::DesignEditor;

/// What the file of a [`DesignSession`] has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesignFile {
    /// One theme: a [`UiLayoutTheme`].
    Theme,
    /// A [`UiLayoutFiles`], with its themes in their own files.
    Catalog,
    /// Everything in one file: a [`UiDesignDocument`]. What a catalog is exported to, and the backups.
    Document,
}

/// Which design the app uses when it starts, kept in [`PathConfig::default_ui_design_path`].
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct UiDefaultDesign {
    file: PathBuf,
}

/// A design open: used by the app, or only edited.
struct DesignSession {
    /// Kept while it is open: the one of its tab.
    id: u64,
    path: PathBuf,
    /// Where its icons are too.
    fs: CurrentWorkingDirectory,
    file: DesignFile,
    document: Rc<UiDesignDocument>,
    originals: BTreeMap<PathBuf, Vec<u8>>,
    undo: Vec<Rc<UiDesignDocument>>,
    status: String,
    dirty: bool,
    icons: BTreeMap<PathBuf, Option<Texture>>,
    /// The names drawn with this document: the editor lists them too, even if the file says nothing about them.
    seen: BTreeSet<String>,
    view: editor::DesignView,
}

/// The style and the theme given to the ui for the design chosen by the user, made from this document.
struct UsedDesign {
    document: Rc<UiDesignDocument>,
    style: Rc<UiStyle>,
    theme: Rc<UiDrawTheme>,
}

/// The designs open, and which one the app uses.
#[derive(Default)]
struct Designs {
    open: Vec<DesignSession>,
    next_id: u64,
    /// The ones the app loaded ([`UiDesign::load`], [`Sources::set_sources`]): the last one is over the others.
    app: Vec<u64>,
    sources: Vec<FsSource>,
    /// The one chosen by the user ([`UiDesign::apply`]), over the one of the app.
    applied: Option<u64>,
    /// The file used when the app starts.
    default: Option<PathBuf>,
    used: Option<UsedDesign>,
    /// The style and the theme of the ui, before the ones of [`Self::used`].
    base: Option<(Rc<UiStyle>, Rc<UiDrawTheme>)>,
    editor: DesignEditor,
}
thread_local! {
    static DESIGNS: RefCell<Designs> = RefCell::new(Designs::default());
}

// Normalize aliases before checking duplicate files or external modifications.
fn design_path(root: &Path, file: impl AsRef<Path>) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in root.join(file).components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            component => {
                normalized.push(component.as_os_str());
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::canonicalize(&normalized).unwrap_or(normalized)
    }
    #[cfg(target_arch = "wasm32")]
    {
        normalized
    }
}

/// How a path is shown, copied and kept: relative to the current directory if it is inside.
fn short_path(path: &Path) -> PathBuf {
    if let Ok(relative) = path.strip_prefix(design_path(Path::new(""), PathBuf::current()))
        && !relative.as_os_str().is_empty()
    {
        // The same on every platform: it is kept in a file.
        return PathBuf::from(relative.to_string_lossy().replace('\\', "/"));
    }
    // The long form of Windows.
    path.to_str().and_then(|path| path.strip_prefix(r"\\?\")).map_or_else(|| path.to_path_buf(), PathBuf::from)
}

/// JSON for a `.json`, else RON.
fn is_json(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
}
fn encode<T: serde::Serialize>(path: &Path, value: &T) -> Result<Vec<u8>, String> {
    let text = if is_json(path) { value.to_json() } else { value.to_ron() };
    text.map(String::into_bytes).map_err(|error| error.to_string())
}
fn decode<T: serde::de::DeserializeOwned>(path: &Path, bytes: &[u8]) -> Result<T, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    let value = if is_json(path) { T::from_json(text) } else { T::from_ron(text) };
    value.map_err(|error| format!("{}: {error}", path.display()))
}
fn read(path: &Path) -> Result<Vec<u8>, String> {
    Ok(Fs.read_bytes_at(path).map_err(|error| format!("{}: {error}", path.display()))?.into_owned())
}
/// A document with only this theme: the one of a theme file.
fn theme_document(path: &Path, theme: UiLayoutTheme<UiDrawTheme>) -> UiDesignDocument {
    let name = path.file_name().map_or_else(|| "theme.ron".to_owned(), |name| name.to_string_lossy().into_owned());
    UiDesignDocument { catalog: UiLayoutFiles { themes: vec![name], ..UiLayoutFiles::default() }, themes: vec![theme] }
}

impl DesignSession {
    fn new(path: PathBuf, file: DesignFile, document: UiDesignDocument, originals: BTreeMap<PathBuf, Vec<u8>>) -> Self {
        Self {
            id: 0,
            path,
            fs: Fs.current(),
            file,
            document: Rc::new(document),
            dirty: originals.is_empty(),
            originals,
            undo: Vec::new(),
            status: "Loaded. Edits preview immediately; Save writes files.".into(),
            icons: BTreeMap::new(),
            seen: BTreeSet::new(),
            view: editor::DesignView::default(),
        }
    }

    fn load(path: PathBuf) -> Result<Self, String> {
        let path = design_path(Path::new(""), path);
        let bytes = read(&path)?;
        // Every field of a catalog and of a theme is optional: what the file has says which one it is.
        let (file, document, originals) = if let Ok(document) = decode::<UiDesignDocument>(&path, &bytes) {
            (DesignFile::Document, document, BTreeMap::from([(path.clone(), bytes)]))
        } else if let Ok(catalog) = decode::<UiLayoutFiles>(&path, &bytes)
            && !catalog.themes.is_empty()
        {
            catalog.validate()?;
            let mut originals = BTreeMap::from([(path.clone(), bytes)]);
            let mut themes = Vec::new();
            for file in &catalog.themes {
                let theme_path = design_path(path.parent().unwrap_or(Path::new(".")), file);
                if theme_path == path || originals.contains_key(&theme_path) {
                    return Err("Theme files must be distinct from each other and the catalog".into());
                }
                let bytes = read(&theme_path)?;
                themes.push(decode(&theme_path, &bytes)?);
                originals.insert(theme_path, bytes);
            }
            (DesignFile::Catalog, UiDesignDocument { catalog, themes }, originals)
        } else {
            let theme = decode::<UiLayoutTheme<UiDrawTheme>>(&path, &bytes)?;
            let text = String::from_utf8_lossy(&bytes);
            if !["name", "style", "theme"].iter().any(|field| str::contains(&text, field)) {
                return Err(format!("{}: not a design of the ui (no name, style or theme)", path.display()));
            }
            (DesignFile::Theme, theme_document(&path, theme), BTreeMap::from([(path.clone(), bytes)]))
        };
        document.validate()?;
        Ok(Self::new(path, file, document, originals))
    }

    /// Its name in a tab: the one of its file.
    fn name(&self) -> String {
        self.path.file_stem().map_or_else(|| "design".to_owned(), |name| name.to_string_lossy().into_owned())
    }
    /// The theme the app has with it.
    fn theme(&self) -> &UiLayoutTheme<UiDrawTheme> {
        &self.document.themes[self.document.catalog.default_theme]
    }
    /// What it is exported to at `path`, in one file.
    fn export(&self, path: &Path) -> Result<Vec<u8>, String> {
        match self.file {
            DesignFile::Theme => encode(path, self.theme()),
            DesignFile::Catalog | DesignFile::Document => encode(path, &*self.document),
        }
    }

    /// Back to its files. The edits not saved are kept in the backups.
    fn reload(&mut self) -> Result<(), String> {
        let loaded = Self::load(self.path.clone())?;
        if self.dirty {
            self.backup_preview()?;
        }
        *self = Self { id: self.id, seen: std::mem::take(&mut self.seen), status: "Reloaded from its files".into(), ..loaded };
        Ok(())
    }
    fn undo(&mut self) -> Result<(), String> {
        if let Some(previous) = self.undo.last().cloned() {
            self.backup_preview()?;
            self.undo.pop();
            self.document = previous;
            self.icons.clear();
            self.dirty = true;
            self.view = editor::DesignView::default();
            self.status = "Restored previous preview. Save to keep it.".into();
        }
        Ok(())
    }

    fn backup_dir(&self) -> PathBuf {
        self.path.parent().unwrap_or(Path::new(".")).join(".tmp/ui-layouts")
    }

    fn backup_preview(&self) -> Result<PathBuf, String> {
        let path = Fs.free_path_now_at(self.backup_dir(), "ron").map_err(|e| e.to_string())?;
        let text = self.document.to_ron().map_err(|e| e.to_string())?;
        Fs.write_bytes_at(&path, text.into_bytes()).map_err(|e| e.to_string())?;
        Ok(path)
    }

    fn accept(&mut self, document: UiDesignDocument) -> Result<(), String> {
        document.validate()?;
        if self.file == DesignFile::Theme && (document.themes.len() != 1 || !document.catalog.widgets.is_empty()) {
            return Err("A theme file only has one theme: the named widgets go in a catalog".into());
        }
        let backup = self.backup_preview()?;
        self.undo.push(self.document.clone());
        if self.undo.len() > 32 {
            self.undo.remove(0);
        }
        self.document = Rc::new(document);
        self.icons.clear();
        self.dirty = true;
        self.status = format!("Preview updated. Previous version: {}", backup.display());
        Ok(())
    }

    fn save(&mut self) -> Result<(), String> {
        self.document.validate()?;
        let root = self.path.parent().unwrap_or(Path::new("."));
        let mut writes = BTreeMap::new();
        match self.file {
            DesignFile::Theme | DesignFile::Document => {
                writes.insert(self.path.clone(), self.export(&self.path)?);
            }
            DesignFile::Catalog => {
                for (file, theme) in self.document.catalog.themes.iter().zip(&self.document.themes) {
                    let path = design_path(root, file);
                    if path == self.path || writes.contains_key(&path) {
                        return Err("Theme paths overlap the catalog or another theme".into());
                    }
                    let bytes = encode(&path, theme)?;
                    writes.insert(path, bytes);
                }
                writes.insert(self.path.clone(), encode(&self.path, &self.document.catalog)?);
            }
        }
        // Never overwrite another editor's changes. All files are encoded and
        // backed up before the first replacement. Fs writes atomically with the
        // engine's default fs_atomic_create feature.
        for path in writes.keys() {
            if Fs.exist_at(path) {
                let current = Fs.read_bytes_at(path).map_err(|e| e.to_string())?;
                if self.originals.get(path).map(Vec::as_slice) != Some(current.as_ref()) {
                    return Err(format!("{} changed on disk; reload before saving", path.display()));
                }
            } else if self.originals.contains_key(path) {
                return Err(format!("{} was removed on disk; reload before saving", path.display()));
            }
        }
        let backup = Fs.free_path_now_at(self.backup_dir(), "").map_err(|e| e.to_string())?;
        for (index, (path, _)) in writes.iter().enumerate() {
            if let Some(bytes) = self.originals.get(path) {
                Fs.write_bytes_at(backup.join(format!("{index}.ron")), bytes.clone())
                    .map_err(|e| e.to_string())?;
            }
        }
        let index = writes
            .keys()
            .enumerate()
            .map(|(i, path)| format!("{i}.ron = {}\n", path.display()))
            .collect::<String>();
        Fs.write_bytes_at(backup.join("files.txt"), index.into_bytes()).map_err(|e| e.to_string())?;
        let mut written = Vec::new();
        for (path, bytes) in &writes {
            if let Err(error) = Fs.write_bytes_at(path, bytes.clone()) {
                // Best-effort rollback; the complete disk backup remains available.
                let mut rollback_errors = Vec::new();
                for path in written.iter().chain(std::iter::once(path)) {
                    if let Some(previous) = self.originals.get(path) {
                        if let Err(error) = Fs.write_bytes_at(path, previous.clone()) {
                            rollback_errors.push(error.to_string());
                        }
                    } else if Fs.exist_at(path) {
                        if let Err(error) = Fs.remove_at(path) {
                            rollback_errors.push(error.to_string());
                        }
                    }
                }
                return Err(format!(
                    "Save failed: {error}. Backup: {}. Rollback errors: {rollback_errors:?}",
                    backup.display()
                ));
            }
            written.push(path.clone());
        }
        self.originals = writes;
        self.dirty = false;
        self.status = format!("Saved. Previous files: {}", backup.display());
        Ok(())
    }
}

impl Designs {
    fn get(&self, id: Option<u64>) -> Option<&DesignSession> {
        self.open.iter().find(|session| Some(session.id) == id)
    }
    fn get_mut(&mut self, id: Option<u64>) -> Option<&mut DesignSession> {
        self.open.iter_mut().find(|session| Some(session.id) == id)
    }
    /// The one whose names are used. A theme alone has none: it only changes the style, the names are the ones of the app.
    fn current(&self) -> Option<u64> {
        match self.get(self.applied) {
            Some(session) if session.file != DesignFile::Theme || self.app.is_empty() => Some(session.id),
            _ => self.app.iter().rev().copied().find(|id| self.get(Some(*id)).is_some_and(|session| session.file != DesignFile::Theme)).or(self.app.last().copied()),
        }
    }
    /// The one that has the presentation of `name`: a source over the others only has what it changes.
    fn named(&self, name: &str) -> Option<u64> {
        let current = self.current();
        let has = |id: &u64| self.get(Some(*id)).is_some_and(|session| session.document.catalog.widgets.contains_key(name));
        match current {
            Some(id) if self.app.iter().any(|app| *app == id) => self.app.iter().rev().copied().find(has).or(current),
            _ => current,
        }
    }
    /// Uses them for the app. The previous ones that are no longer used are forgotten.
    fn set_app(&mut self, app: Vec<u64>, sources: Vec<FsSource>) {
        let previous = std::mem::replace(&mut self.app, app);
        self.sources = sources;
        for id in previous {
            if let Err(error) = self.close(id) {
                warn!("can't keep the edits of a design of the ui: {error}");
            }
        }
    }
    /// The one whose style is used.
    fn styled(&self) -> Option<u64> {
        self.applied.or(self.app.last().copied())
    }

    fn find(&self, path: &Path) -> Option<u64> {
        let path = design_path(Path::new(""), path);
        self.open.iter().find(|session| design_path(Path::new(""), &session.path) == path).map(|session| session.id)
    }
    /// Adds it with a new id, or in the place of the one that has this `id`.
    fn insert(&mut self, mut session: DesignSession, id: Option<u64>) -> u64 {
        match self.open.iter_mut().find(|other| Some(other.id) == id) {
            Some(other) => {
                session.id = other.id;
                *other = session;
                other.id
            }
            None => {
                session.id = self.next_id;
                self.next_id += 1;
                self.open.push(session);
                self.next_id - 1
            }
        }
    }
    /// Opens a file to edit it. Already open: its edits are kept.
    fn open(&mut self, path: &Path) -> Result<u64, String> {
        match self.find(path) {
            Some(id) => Ok(id),
            None => Ok(self.insert(DesignSession::load(path.to_path_buf())?, None)),
        }
    }
    /// A new design in [`PathConfig::ui_design_dir`], not written before it is saved. `name`: the one of its file, if it is free.
    fn create(&mut self, name: &str, mut theme: UiLayoutTheme<UiDrawTheme>) -> u64 {
        let paths = std::iter::once(format!("{name}.ron")).chain((2..).map(|index| format!("{name}_{index}.ron")));
        let path = paths.map(|name| PathBuf::from(format!("{}/{name}", Path::ui_design_dir().display()))).find(|path| !Fs.exist_at(path) && self.find(path).is_none()).expect("a free name");
        if let Some(name) = path.file_stem() {
            theme.name = name.to_string_lossy().into_owned();
        }
        let document = theme_document(&path, theme);
        let mut session = DesignSession::new(path, DesignFile::Theme, document, BTreeMap::new());
        session.status = "New: Save writes its file.".into();
        self.insert(session, None)
    }
    /// Forgets a design, unless the app uses it. The edits not saved are kept in the backups: gives where.
    fn close(&mut self, id: u64) -> Result<Option<PathBuf>, String> {
        if self.app.iter().any(|app| *app == id) || self.applied == Some(id) {
            return Ok(None);
        }
        let backup = match self.get(Some(id)) {
            Some(session) if session.dirty => Some(session.backup_preview()?),
            _ => None,
        };
        self.open.retain(|session| session.id != id);
        Ok(backup)
    }

    fn is_default(&self, path: &Path) -> bool {
        self.default.as_ref().is_some_and(|default| design_path(Path::new(""), default) == design_path(Path::new(""), path))
    }
    /// The file used when the app starts. `None`: none, the style is the one of the app.
    fn set_default(&mut self, path: Option<&Path>) -> Result<(), String> {
        let kept = Path::default_ui_design_path();
        match path {
            Some(path) => {
                // It must load.
                DesignSession::load(path.to_path_buf())?;
                let default = UiDefaultDesign { file: short_path(&design_path(Path::new(""), path)) };
                Fs.write_bytes_at(kept, encode(kept, &default)?).map_err(|error| error.to_string())?;
                self.default = Some(default.file);
            }
            None => {
                match Fs.remove_at(kept) {
                    Err(error) if error.kind() != hexga::io::IoErrorKind::NotFound => return Err(error.to_string()),
                    _ => {}
                }
                self.default = None;
            }
        }
        Ok(())
    }

    /// Gives the style of the design chosen by the user to `ui`, or gives back the one it had. A style set by the app since is
    /// kept for later.
    fn style(&mut self, ui: &mut UiState<UiDrawTheme>) {
        let chosen = self.get(self.applied).map(|session| (session.document.clone(), session.theme()));
        let Some((document, theme)) = chosen else {
            if let (Some(used), Some((style, theme))) = (self.used.take(), self.base.take()) {
                if Rc::ptr_eq(&ui.style(), &used.style) {
                    ui.set_style(style);
                }
                if Rc::ptr_eq(&ui.theme(), &used.theme) {
                    ui.set_theme(theme);
                }
            }
            return;
        };
        let (style, painter) = (ui.style(), ui.theme());
        let next = match &self.used {
            Some(used) if Rc::ptr_eq(&used.document, &document) => None,
            _ => Some(UsedDesign { style: Rc::new(theme.style.clone()), theme: Rc::new(theme.theme.clone()), document }),
        };
        let kept = self.used.as_ref().zip(self.base.take());
        let base = match kept {
            Some((used, base)) => (if Rc::ptr_eq(&style, &used.style) { base.0 } else { style }, if Rc::ptr_eq(&painter, &used.theme) { base.1 } else { painter }),
            None => (style, painter),
        };
        self.base = Some(base);
        if next.is_some() {
            self.used = next;
        }
        if let Some(used) = &self.used {
            ui.set_style(used.style.clone());
            ui.set_theme(used.theme.clone());
        }
    }
}

/// When a frame begins: `ui` has the style of the design chosen by the user, if any.
pub(crate) fn style_ui(ui: &mut UiState<UiDrawTheme>) {
    DESIGNS.with_borrow_mut(|designs| designs.style(ui));
}

/// The designs of the ui: files with its style, its theme and how the named elements are shown.
///
/// The app calls [`Self::load`] once (or [`Sources::set_sources`], for a design and the mods over it), then draws semantic names with [`UiDesignExt`]. In the UI design panel of the debug menu,
/// several files can be open and edited, and the user chooses the one the app uses: its style then replaces the one of the whole
/// ui, even if the app loads none. The default one ([`Self::set_default`]) is used as soon as the app starts.
///
/// Three kinds of files, in RON or in JSON (`.json`): a theme ([`UiLayoutTheme`]), a catalog that references some
/// ([`UiLayoutFiles`]), and everything in one file ([`UiDesignDocument`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct UiDesign;
impl UiDesign {
    /// Opens the design of the app, and uses it alone (see [`Sources::set_sources`] for many of them), under the one chosen by the user if any. A failed load leaves the current design
    /// untouched.
    pub fn load(self, path: impl AsRef<Path>) -> Result<(), String> {
        let source = FsSource::from(path.as_ref());
        let path = Fs.resolve_path(path).map_err(|e| e.to_string())?;
        let session = DesignSession::load(path)?;
        DESIGNS.with_borrow_mut(|designs| {
            let replaced = designs.find(&session.path).or(designs.app.last().copied().filter(|app| designs.applied != Some(*app)));
            let app = designs.insert(session, replaced);
            designs.set_app(vec![app], vec![source]);
        });
        Ok(())
    }
    /// Uses the design of this file for the whole ui, over the one of the app and its style. `None`: back to the ones of the app.
    ///
    /// The elements drawn with a style given by the code ([`UiDrawer::ui_scope_style`]) keep it.
    pub fn apply(self, path: Option<&Path>) -> Result<(), String> {
        DESIGNS.with_borrow_mut(|designs| {
            designs.applied = match path {
                Some(path) => Some(designs.open(&Fs.resolve_path(path).map_err(|e| e.to_string())?)?),
                None => None,
            };
            Ok(())
        })
    }
    /// The file of the design used when the app starts.
    pub fn default_path(self) -> Option<PathBuf> {
        DESIGNS.with_borrow(|designs| designs.default.clone())
    }
    /// Uses the design of this file each time the app starts, like with [`Self::apply`]: kept in
    /// [`PathConfig::default_ui_design_path`]. `None`: only the one of the app.
    pub fn set_default(self, path: Option<&Path>) -> Result<(), String> {
        DESIGNS.with_borrow_mut(|designs| designs.set_default(path))
    }
    /// When the app starts, before it draws: its default design.
    pub(crate) fn load_default(self) {
        let kept = Path::default_ui_design_path();
        if !Fs.exist_at(kept) {
            return;
        }
        let loaded = read(kept).and_then(|bytes| decode::<UiDefaultDesign>(kept, &bytes)).and_then(|default| {
            DESIGNS.with_borrow_mut(|designs| designs.default = Some(default.file.clone()));
            self.apply(Some(&default.file))
        });
        if let Err(error) = loaded {
            warn!("can't use the default design of the ui: {error}");
        }
    }

    /// The document whose names are used.
    pub fn document(self) -> Option<Rc<UiDesignDocument>> {
        DESIGNS.with_borrow(|designs| designs.get(designs.current()).map(|session| session.document.clone()))
    }
    /// The style and the theme in use: the ones of the design chosen by the user, else of the one of the app.
    pub fn theme(self) -> Option<UiLayoutTheme<UiDrawTheme>> {
        DESIGNS.with_borrow(|designs| designs.get(designs.styled()).map(|session| session.theme().clone()))
    }
    /// The file of [`Self::document`].
    pub fn path(self) -> Option<PathBuf> {
        DESIGNS.with_borrow(|designs| designs.get(designs.current()).map(|session| session.path.clone()))
    }
    /// Validate, back up, and preview an edited [`Self::document`] without saving over files.
    pub fn edit(self, document: UiDesignDocument) -> Result<(), String> {
        self.with_current(|session| session.accept(document))
    }
    /// Writes the files of [`Self::document`].
    pub fn save(self) -> Result<(), String> {
        self.with_current(DesignSession::save)
    }
    fn with_current(self, f: impl FnOnce(&mut DesignSession) -> Result<(), String>) -> Result<(), String> {
        DESIGNS.with_borrow_mut(|designs| {
            let current = designs.current();
            f(designs.get_mut(current).ok_or("No UI design loaded")?)
        })
    }
    /// The editor of the designs, in tabs: the files, then each design open. It takes the space left, and can also be embedded in
    /// the application, not only in the debug menu.
    pub fn editor(self, ui: &mut Draw) {
        let mut designs = DESIGNS.take();
        designs.show(ui);
        DESIGNS.set(designs);
    }
}

/// The files of the design of the app: themes and catalogs. The style is the one of the last source, and the presentation of a name the one
/// of the last source that has it: a mod can be a theme alone, or a catalog with a few names.
///
/// A file already open keeps its edits. The design chosen by the user ([`UiDesign::apply`]) is over all of them.
impl Sources for UiDesign {
    fn sources(&self) -> Vec<FsSource> {
        DESIGNS.with_borrow(|designs| designs.sources.clone())
    }
    fn set_sources<S: Into<FsSource>>(&mut self, sources: impl IntoIterator<Item = S>) {
        let sources: Vec<FsSource> = sources.into_iter().map(Into::into).collect();
        DESIGNS.with_borrow_mut(|designs| {
            let mut app = Vec::new();
            for source in &sources {
                match source.read(|path| designs.open(&Fs.resolve_path(path).map_err(|error| error.to_string())?)) {
                    Ok(id) => {
                        // Twice the same file: where it is the last time.
                        app.retain(|other| *other != id);
                        app.push(id);
                    }
                    Err(error) => warn!("can't read the design of the ui {}: {error}", source.path.display()),
                }
            }
            designs.set_app(app, sources);
        });
    }
}

/// The presentation of `name`, and the document it is in.
fn layout_of(name: &str) -> (UiWidgetLayout, Option<Rc<UiDesignDocument>>) {
    DESIGNS.with_borrow_mut(|designs| {
        let current = designs.current();
        let Some(session) = designs.get_mut(current) else {
            return Default::default();
        };
        if !session.seen.contains(name) {
            session.seen.insert(name.to_owned());
        }
        let document = designs.get(designs.named(name)).map(|session| session.document.clone());
        (document.as_ref().and_then(|document| document.catalog.widgets.get(name)).cloned().unwrap_or_default(), document)
    })
}

/// Draws with the presentation of `name`: its style while it lives, the rest for the next element.
fn scope_layout<'a>(ui: &'a mut Draw, name: &str, layout: &UiWidgetLayout, document: Option<&UiDesignDocument>) -> UiStyleScope<'a, Draw> {
    let (style, theme) = match document.and_then(|d| layout.theme.map(|index| &d.themes[index])) {
        Some(theme) => (layout.style.apply(&theme.style), Rc::new(theme.theme.clone())),
        None => (layout.style.apply(&ui.ui_style()), ui.ui_theme()),
    };
    let mut scoped = ui.ui_scope_style_theme(style, theme);
    scoped.ui_name(name).ui_set_look(layout.look);
    if let Some(size) = layout.size {
        scoped.ui_set_next_size(size);
    }
    if let Some(align) = layout.align {
        scoped.ui_align(align);
    }
    scoped
}

fn named(ui: &mut Draw, name: &str, f: impl FnOnce(&mut Draw, &UiWidgetLayout, Option<Texture>)) {
    let (layout, document) = layout_of(name);
    let icon = layout.icon.as_ref().and_then(|file| {
        DESIGNS.with_borrow_mut(|designs| {
            let named = designs.named(name);
            let session = designs.get_mut(named)?;
            let path = session.path.parent().unwrap_or(Path::new(".")).join(file);
            if !session.icons.contains_key(&path) {
                let icon = match Fs.scope_fn_with(session.fs.clone(), |_| Texture::load(&path)) {
                    Ok(icon) => Some(icon),
                    Err(error) => {
                        session.status = format!("Icon {}: {error}", path.display());
                        None
                    }
                };
                session.icons.insert(path.clone(), icon);
            }
            session.icons.get(&path).cloned().flatten()
        })
    });
    f(&mut scope_layout(ui, name, &layout, document.as_deref()), &layout, icon);
}

/// Semantic UI calls: code owns behavior and values; the catalog owns appearance.
pub trait UiDesignExt {
    /// The next element has the presentation of `name` in the catalog: its look (tabs, a combo box, a knob...), its size, its
    /// alignment and its style. The code only says what to draw, a designer chooses how in the editor or in the files.
    ///
    /// Several elements can share a name: it isn't their id.
    ///
    /// ```ignore
    /// ui.ui_named("difficulty").ui_choice(&mut difficulty, &[(Difficulty::Easy, "Easy"), (Difficulty::Hard, "Hard")]);
    /// ui.ui_named("volume").ui_number(&mut volume, 0.0..=1.);
    /// ```
    fn ui_named(&mut self, name: &str) -> UiStyleScope<'_, Draw>;
    fn ui_named_button(&mut self, name: &str) -> UiOutput<UiInteraction>;
    fn ui_named_text(&mut self, name: &str);
    fn ui_named_text_value(&mut self, name: &str, text: impl UiFormat);
    fn ui_named_panel<R>(&mut self, name: &str, draw: impl FnOnce(&mut Draw) -> R) -> R;
    /// Apply the default theme for this scope. Named layouts inherit it unless overridden.
    fn ui_design<R>(&mut self, draw: impl FnOnce(&mut Draw) -> R) -> R;
}
impl UiDesignExt for Draw {
    fn ui_named(&mut self, name: &str) -> UiStyleScope<'_, Draw> {
        let (layout, document) = layout_of(name);
        scope_layout(self, name, &layout, document.as_deref())
    }
    fn ui_named_button(&mut self, name: &str) -> UiOutput<UiInteraction> {
        let mut output = None;
        named(self, name, |ui, layout, icon| {
            output = Some(ui.ui_add(UiButton::new(DesignContent {
                text: layout.text.as_deref().unwrap_or(name),
                icon,
            })));
        });
        output.unwrap()
    }
    fn ui_named_text(&mut self, name: &str) {
        named(self, name, |ui, layout, _| {
            ui.ui_text(layout.text.as_deref().unwrap_or(name));
        });
    }
    fn ui_named_text_value(&mut self, name: &str, text: impl UiFormat) {
        named(self, name, |ui, _, _| {
            ui.ui_text(text);
        });
    }
    fn ui_named_panel<R>(&mut self, name: &str, draw: impl FnOnce(&mut Draw) -> R) -> R {
        let mut output = None;
        named(self, name, |ui, layout, _| {
            let size = layout.size.unwrap_or(UiVec::ZERO);
            let mut panel = if let Some(align) = layout.align {
                // A named panel can be centered within all remaining room, not
                // merely align its text inside its own already-sized rectangle.
                let mut alloc = ui.ui_set_next_size(None).ui_alloc(UiVec::ZERO);
                let wanted = ui.ui_world(&size);
                let wanted = vec2(
                    if wanted.x > 0. { wanted.x } else { alloc.rect.size.x },
                    if wanted.y > 0. { wanted.y } else { alloc.rect.size.y },
                );
                alloc.rect = align.place(alloc.rect, wanted);
                alloc.clip = ui.ui_clip_of(alloc.rect, alloc.clip);
                ui.ui_panel_in(&alloc, layout.axis)
            } else {
                ui.ui_panel(size, layout.axis)
            };
            output = Some(draw(&mut panel));
        });
        output.unwrap()
    }
    fn ui_design<R>(&mut self, draw: impl FnOnce(&mut Draw) -> R) -> R {
        if let Some(theme) = UiDesign.theme() {
            let mut scoped = self.ui_scope_style(theme.style);
            let mut scoped = scoped.ui_scope_theme(theme.theme);
            draw(&mut scoped)
        } else {
            draw(self)
        }
    }
}

struct DesignContent<'a> {
    text: &'a str,
    icon: Option<Texture>,
}
impl UiElement<Draw> for DesignContent<'_> {
    fn ui_size(&self, ui: &mut Draw) -> UiVec {
        let text = ui.ui_text_size(self.text, UiTextKind::Body);
        let extra = if self.icon.is_some() { text.y * 1.4 } else { 0. };
        UiFloat::value_vec(vec2(text.x + extra, text.y))
    }
}
impl Drawable<Draw> for DesignContent<'_> {
    type Output = ();
    fn draw_in(&self, ui: &mut Draw) {
        let size = self.ui_size(ui);
        let mut row = ui.ui_container(size, UiSeparatorAxis::X);
        if let Some(icon) = &self.icon {
            row.ui_add(UiImage::new(icon, UiVec::splat(size.y)).with_aspect(icon.size().to_float()));
        }
        row.ui_align(UiAlign::CENTER).ui_text(self.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("hexga-ui-design-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&path).unwrap();
            let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("../hexga_ui/examples/data_driven/design");
            for name in ["layouts.ron", "garden.ron", "arcade.ron"] {
                std::fs::copy(bundled.join(name), path.join(name)).unwrap();
            }
            Self(path)
        }
        fn load(&self) -> DesignSession {
            DesignSession::load(self.0.join("layouts.ron")).unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn bundled_files_load_and_roundtrip_without_gpu() {
        let fixture = Fixture::new();
        let session = fixture.load();
        assert_eq!(session.document.themes.len(), 2);
        assert_eq!(session.document.catalog.widgets["options"].icon.as_deref(), Some("ferris.png"));
        let text = session.document.to_ron().unwrap();
        assert_eq!(UiDesignDocument::from_ron(&text).unwrap(), *session.document);
    }

    #[test]
    fn live_edits_backup_previous_model_save_and_reload() {
        let fixture = Fixture::new();
        let mut session = fixture.load();
        let before = session.document.clone();
        let original_file = std::fs::read(fixture.0.join("garden.ron")).unwrap();
        let mut draft = (*before).clone();
        draft.themes[0].theme.shape = UiThemeShape::Outline;
        draft.catalog.widgets.get_mut("game_over").unwrap().text = Some("Restart".into());
        session.accept(draft.clone()).unwrap();
        assert_eq!(session.undo[0], before);
        assert_eq!(std::fs::read(fixture.0.join("garden.ron")).unwrap(), original_file);
        assert!(std::fs::read_dir(session.backup_dir()).unwrap().next().is_some());
        session.save().unwrap();
        assert!(!session.dirty);
        assert_eq!(*fixture.load().document, draft);
        assert!(session.status.as_str().contains("Previous files"));
    }

    #[test]
    fn bad_references_and_external_edits_do_not_overwrite_data() {
        let fixture = Fixture::new();
        let mut session = fixture.load();
        let before = session.document.clone();
        let mut draft = (*before).clone();
        draft.catalog.widgets.get_mut("game_over").unwrap().theme = Some(999);
        assert!(session.accept(draft).is_err());
        assert_eq!(session.document, before);
        let external = b"// edited outside the app\n()";
        std::fs::write(fixture.0.join("garden.ron"), external).unwrap();
        assert!(session.save().unwrap_err().as_str().contains("changed on disk"));
        assert_eq!(std::fs::read(fixture.0.join("garden.ron")).unwrap(), external);
    }

    #[test]
    fn a_theme_file_is_a_design_and_a_document_too() {
        let fixture = Fixture::new();
        let mut session = DesignSession::load(fixture.0.join("garden.ron")).unwrap();
        assert_eq!((session.file, session.theme().name.as_str()), (DesignFile::Theme, "Garden"));
        let mut draft = (*session.document).clone();
        draft.themes[0].name = "Forest".into();
        session.accept(draft.clone()).unwrap();
        session.save().unwrap();
        assert_eq!(DesignSession::load(session.path.clone()).unwrap().theme().name, "Forest");
        // The catalog that references it has it too.
        assert_eq!(fixture.load().document.themes[0].name, "Forest");
        draft.catalog.widgets.insert("title".into(), UiWidgetLayout::default());
        assert!(session.accept(draft).is_err());

        // Exported to one file, in RON or in JSON, and loaded back.
        let catalog = fixture.load();
        for (session, file, name) in [(&catalog, DesignFile::Document, "all.json"), (&catalog, DesignFile::Document, "all.ron"), (&session, DesignFile::Theme, "one.json")] {
            let path = fixture.0.join(name);
            std::fs::write(&path, session.export(&path).unwrap()).unwrap();
            let loaded = DesignSession::load(path).unwrap();
            assert_eq!((loaded.file, &loaded.document.themes), (file, &session.document.themes));
        }
        std::fs::write(fixture.0.join("other.ron"), "(volume: 3)").unwrap();
        assert!(DesignSession::load(fixture.0.join("other.ron")).is_err());
    }

    #[test]
    fn one_design_is_used_at_once_over_the_one_of_the_app() {
        let fixture = Fixture::new();
        let mut designs = Designs::default();
        let mut ui = UiState::<UiDrawTheme>::new();
        let mine = Rc::new(UiStyle::LIGHT);
        ui.set_style(mine.clone());
        let app = designs.insert(fixture.load(), None);
        designs.app = vec![app];
        // The app has its own scope for its design: the ui keeps its style.
        designs.style(&mut ui);
        assert!(Rc::ptr_eq(&ui.style(), &mine));

        let arcade = designs.open(&fixture.0.join("arcade.ron")).unwrap();
        assert_eq!(designs.open(&fixture.0.join("arcade.ron")), Ok(arcade));
        designs.applied = Some(arcade);
        designs.style(&mut ui);
        assert_eq!(*ui.style(), designs.get(Some(arcade)).unwrap().theme().style);
        // Its style, with the names of the app.
        assert_eq!((designs.styled(), designs.current()), (Some(arcade), Some(app)));
        // An edit is seen at the next frame.
        let session = designs.get_mut(Some(arcade)).unwrap();
        let mut draft = (*session.document).clone();
        draft.themes[0].style.margin_coef = 3.;
        session.accept(draft).unwrap();
        designs.style(&mut ui);
        assert_eq!(ui.style().margin_coef, 3.);
        // Used: it can't be forgotten.
        assert_eq!(designs.close(arcade), Ok(None));
        assert_eq!(designs.open.len(), 2);

        designs.applied = None;
        designs.style(&mut ui);
        assert!(Rc::ptr_eq(&ui.style(), &mine));
        // Its edits not saved are kept in a backup.
        assert!(designs.close(arcade).unwrap().is_some_and(|backup| DesignSession::load(backup).is_ok()));
        assert_eq!(designs.open.len(), 1);
    }

    #[test]
    fn the_last_source_is_over_the_others() {
        let fixture = Fixture::new();
        let path = |name: &str| fixture.0.join(name);
        // A mod with a single name, then another one with a theme alone.
        let mut document = (*fixture.load().document).clone();
        document.catalog.widgets.retain(|name, _| name == "game_over");
        document.catalog.widgets.get_mut("game_over").unwrap().text = Some("From the mod".into());
        std::fs::write(path("mod.ron"), document.to_ron().unwrap()).unwrap();

        let text = |name: &str| layout_of(name).0.text;
        let of_the_app = fixture.load().document.catalog.widgets["options"].text.clone();
        UiDesign.set_sources([path("layouts.ron"), path("mod.ron"), path("arcade.ron")]);
        assert_eq!((text("game_over").as_deref(), text("options")), (Some("From the mod"), of_the_app.clone()));
        assert_eq!(UiDesign.theme().unwrap(), fixture.load().document.themes[1]);

        // One that can't be read is skipped.
        UiDesign.set_sources([path("layouts.ron"), path("not_a_file.ron")]);
        assert_ne!(text("game_over").as_deref(), Some("From the mod"));
        assert_eq!((UiDesign.sources().len(), UiDesign.theme()), (2, Some(fixture.load().theme().clone())));
        assert_eq!(DESIGNS.with_borrow(|designs| designs.open.len()), 1);

        UiDesign.set_sources::<PathBuf>([]);
        assert_eq!((UiDesign.theme(), text("options")), (None, None));
    }

    #[test]
    fn new_designs_have_their_own_file() {
        let mut designs = Designs::default();
        let first = designs.create("zz_test", UiLayoutTheme::default());
        let second = designs.create("zz_test", UiLayoutTheme::random(&mut hexga::random::Rng));
        let name = |id| designs.get(Some(id)).map(|session: &DesignSession| (session.name(), session.dirty));
        assert_eq!((name(first), name(second)), (Some(("zz_test".into(), true)), Some(("zz_test_2".into(), true))));
        assert!(!Fs.exist_at(Path::ui_design_dir().join("zz_test.ron")));
    }

    #[test]
    fn duplicate_path_aliases_cannot_overwrite_a_different_theme() {
        let fixture = Fixture::new();
        let mut session = fixture.load();
        let mut draft = (*session.document).clone();
        draft.catalog.themes[1] = "./garden.ron".into();
        session.accept(draft).unwrap();
        assert!(session.save().unwrap_err().as_str().contains("overlap"));
    }

    #[test]
    fn dynamic_scopes_restore_painters_and_state_serialization_fails_explicitly() {
        struct Painter(Rc<std::cell::Cell<usize>>);
        impl UiTheme<Draw> for Painter {
            fn button(&self, _: &mut Draw, _: &UiStyle, _: &UiLook, _: Rect2) {
                self.0.set(self.0.get() + 1);
            }
        }
        let count = Rc::new(std::cell::Cell::new(0));
        let other = Rc::new(std::cell::Cell::new(0));
        let mut draw = Draw;
        {
            let mut scope = draw.ui_scope_dynamic_theme(Some(UiDynTheme::shared(Rc::new(Painter(count.clone())))));
            assert!(
                scope
                    .with_ui(|state| state.to_ron())
                    .unwrap_err()
                    .to_string()
                    .as_str()
                    .contains("dynamic theme")
            );
            scope.ui_paint(|theme, ui, style| theme.button(ui, style, &UiLook::default(), Rect2::ZERO));
            {
                let mut nested = scope.ui_scope_dynamic_theme(Some(UiDynTheme::shared(Rc::new(Painter(other.clone())))));
                nested.ui_paint(|theme, ui, style| theme.button(ui, style, &UiLook::default(), Rect2::ZERO));
            }
            scope.ui_paint(|theme, ui, style| theme.button(ui, style, &UiLook::default(), Rect2::ZERO));
        }
        assert_eq!(count.get(), 2);
        assert_eq!(other.get(), 1);
        assert!(draw.with_ui(|state| state.to_ron()).is_ok());
    }
}
