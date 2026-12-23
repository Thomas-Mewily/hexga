use super::*;

/// A file or a folder, listed by a [`UiFileSystem`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiFileEntry {
    pub name: String,
    /// A folder.
    pub dir: bool,
    /// Its size in bytes (`0` for a folder).
    pub size: u64,
}

/// The files and the folders shown by a [`UiFileDialog`]: the disk ([`UiStdFileSystem`]), files in memory
/// ([`UiMemoryFileSystem`], ex: on the web), an archive... The paths use `/`.
pub trait UiFileSystem {
    /// The files and the folders in the folder `dir`, or why it can't be read.
    fn read_dir(&self, dir: &str) -> Result<Vec<UiFileEntry>, String>;
    /// The text of the file `path`, or why it can't be read.
    fn read_text(&self, path: &str) -> Result<String, String>;
}

/// The paths of a [`UiFileSystem`]: with `/`.
pub struct UiPath;
impl UiPath {
    /// `name` in the folder `dir`.
    pub fn join(dir: &str, name: &str) -> String {
        if dir.is_empty() || dir.ends_with('/') { format!("{dir}{name}") } else { format!("{dir}/{name}") }
    }
    /// The folder of `path`: `None` for a root.
    pub fn parent(path: &str) -> Option<String> {
        let trimmed = path.trim_end_matches('/');
        let (parent, _) = trimmed.rsplit_once('/')?;
        Some(if parent.is_empty() || parent.ends_with(':') { format!("{parent}/") } else { parent.to_string() })
    }
    /// The folders of `path`, each with its own path: `("C:", "C:/"), ("Users", "C:/Users")...`
    pub fn parts(path: &str) -> Vec<(String, String)> {
        let mut parts = Vec::new();
        let mut current = String::new();
        for (i, part) in path.split('/').enumerate() {
            if part.is_empty() && i > 0 {
                continue;
            }
            current = if i == 0 { format!("{part}/") } else { Self::join(&current, part) };
            parts.push((if part.is_empty() { "/".to_string() } else { part.to_string() }, current.clone()));
        }
        parts
    }
}

/// The files of the disk, with `std::fs`. Not on the web.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiStdFileSystem;
#[cfg(not(target_arch = "wasm32"))]
impl UiFileSystem for UiStdFileSystem {
    fn read_dir(&self, dir: &str) -> Result<Vec<UiFileEntry>, String> {
        let entries = std::fs::read_dir(dir).map_err(|error| error.to_string())?;
        Ok(entries
            .filter_map(Result::ok)
            .map(|entry| {
                let metadata = entry.metadata().ok();
                UiFileEntry {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    dir: metadata.as_ref().is_some_and(|metadata| metadata.is_dir()),
                    size: metadata.as_ref().filter(|metadata| metadata.is_file()).map_or(0, |metadata| metadata.len()),
                }
            })
            .collect())
    }
    fn read_text(&self, path: &str) -> Result<String, String> {
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        String::from_utf8(bytes).map_err(|_| "Not a text".to_string())
    }
}

/// Files kept in memory: their paths and their texts. The folders are the parts of their paths.
///
/// ```ignore
/// let files = UiMemoryFileSystem::new([("/docs/readme.md", "# Hello"), ("/src/main.rs", "fn main() {}")]);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiMemoryFileSystem {
    /// The path of each file, and its text.
    pub files: Vec<(String, String)>,
}
impl UiMemoryFileSystem {
    pub fn new(files: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        Self { files: files.into_iter().map(|(path, text)| (path.into(), text.into())).collect() }
    }
}
impl UiFileSystem for UiMemoryFileSystem {
    fn read_dir(&self, dir: &str) -> Result<Vec<UiFileEntry>, String> {
        let prefix = if dir.ends_with('/') { dir.to_string() } else { format!("{dir}/") };
        let mut entries: Vec<UiFileEntry> = Vec::new();
        for (path, text) in &self.files {
            let Some(rest) = path.strip_prefix(&prefix) else { continue };
            let (name, dir) = match rest.split_once('/') {
                Some((folder, _)) => (folder, true),
                None => (rest, false),
            };
            if !entries.iter().any(|entry| entry.name == name) {
                entries.push(UiFileEntry { name: name.to_string(), dir, size: if dir { 0 } else { text.len() as u64 } });
            }
        }
        if entries.is_empty() && !self.files.iter().any(|(path, _)| path.starts_with(&prefix)) {
            return Err(format!("No folder {dir}"));
        }
        Ok(entries)
    }
    fn read_text(&self, path: &str) -> Result<String, String> {
        self.files.iter().find(|(file, _)| file == path).map(|(_, text)| text.clone()).ok_or_else(|| format!("No file {path}"))
    }
}

/// A size in bytes, for a human: `1.2 KB`.
pub struct UiBytes(pub u64);
impl std::fmt::Display for UiBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = self.0 as f64;
        match self.0 {
            0..1024 => write!(f, "{} B", self.0),
            1024..1_048_576 => write!(f, "{:.1} KB", bytes / 1024.),
            1_048_576..1_073_741_824 => write!(f, "{:.1} MB", bytes / 1_048_576.),
            _ => write!(f, "{:.1} GB", bytes / 1_073_741_824.),
        }
    }
}

/// Chooses a file or a folder of a [`UiFileSystem`], drawn in the ui: the path to go back, the files of the folder (sorted by
/// a click on a column), and the name of the file. A double click opens a folder, or chooses a file. Keep it from one frame to
/// the next.
///
/// ```ignore
/// if let Some(path) = dialog.show(ui, &UiStdFileSystem, UiVec::ZERO) {
///     open(&path);
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiFileDialog {
    /// The folder shown.
    pub dir: String,
    /// The name of the file chosen: typed, or clicked.
    pub name: String,
    /// It chooses a folder, not a file.
    pub folders: bool,
    /// The text of its button: `Open`, `Save`...
    pub action: String,
    /// The entries of the folder, read when it changes.
    entries: Option<Result<Vec<UiFileEntry>, String>>,
    sort: Option<(usize, bool)>,
}
impl UiFileDialog {
    /// In the folder `dir`.
    pub fn new(dir: impl Into<String>) -> Self {
        Self { dir: dir.into(), action: "Open".to_string(), ..Default::default() }
    }
    pub fn with_action(self, action: impl Into<String>) -> Self {
        Self { action: action.into(), ..self }
    }
    pub fn with_folders(self, folders: bool) -> Self {
        Self { folders, ..self }
    }
    /// Reload the entries on the next draw.
    pub fn refresh(&mut self) { self.entries = None; }

    /// Goes in the folder `dir`.
    pub fn open(&mut self, dir: impl Into<String>) {
        self.dir = dir.into();
        self.entries = None;
        self.name.clear();
    }

    /// Draws it in the next space of this size: gives the path chosen, in the frame it was.
    pub fn show<D: UiDrawer, F: UiFileSystem + ?Sized>(&mut self, ui: &mut D, files: &F, size: UiVec) -> Option<String> {
        let entries = self.entries.get_or_insert_with(|| {
            files.read_dir(&self.dir).map(|mut entries| {
                entries.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
                entries
            })
        });
        let mut chosen = None;
        let mut go = None;
        let mut panel = ui.ui_panel(size, UiSeparatorAxis::Y);
        // A row as high as a button or a chip (of the path), with their margin. A button fills a row: it is given a size.
        let style = panel.ui_style();
        let button = UiButton::new(UiText::new("A")).ui_size(&mut *panel);
        let chip = UiCheckbox::new(false).with_text("A").with_look(UiToggleLook::Chip).ui_size(&mut *panel);
        let margin = panel.ui_world(&style.margin.y) * style.margin_coef;
        let line = panel.ui_world(&button).y.max(panel.ui_world(&chip).y);
        let height = UiFloat::value(line + margin * 2.);
        let padding = panel.ui_world(&style.button.padding).x;
        // The path.
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
            let up = row.ui_text_size("Up", UiTextKind::Body).x + padding * 2.;
            if let Some(parent) = UiPath::parent(&self.dir)
                && row.ui_set_next_size(UiVec::new(UiFloat::value(up), UiFloat::ZERO)).ui_button("Up").is_clicked()
            {
                go = Some(parent);
            }
            let parts = UiPath::parts(&self.dir);
            let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
            if let Some(i) = row.ui_breadcrumb(&names).value {
                go = Some(parts[i].1.clone());
            }
        }
        // The name and the button, at the bottom.
        panel.ui_at_end();
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
            let width = row.ui_text_size(&self.action, UiTextKind::Body).x + padding * 2.;
            row.ui_id("action").ui_at_end().ui_set_next_size(UiVec::new(UiFloat::value(width), UiFloat::ZERO));
            let can = self.folders || !self.name.is_empty();
            if row.ui_enable(can, UiButton::new(UiText::new(self.action.as_str()))).is_some_and(|button| button.is_clicked()) {
                chosen = Some(if self.name.is_empty() { self.dir.clone() } else { UiPath::join(&self.dir, &self.name) });
            }
            if !self.folders {
                row.ui_set_next_size(UiVec::ZERO);
                if UiTextInput::new().with_placeholder("File name").show(&mut *row, &mut self.name).value.submitted && !self.name.is_empty() {
                    chosen = Some(UiPath::join(&self.dir, &self.name));
                }
            }
        }
        // The entries, sorted by the column clicked.
        match entries {
            Ok(entries) => {
                let mut order: Vec<usize> = (0..entries.len()).collect();
                if let Some((column, ascending)) = self.sort {
                    order.sort_by(|a, b| {
                        let (a, b) = (&entries[*a], &entries[*b]);
                        let by = if column == 1 { a.size.cmp(&b.size) } else { a.name.to_lowercase().cmp(&b.name.to_lowercase()) };
                        let by = if ascending { by } else { by.reverse() };
                        b.dir.cmp(&a.dir).then(by)
                    });
                }
                let selected = order.iter().position(|i| entries[*i].name == self.name);
                let table = UiTable::new(&["Name", "Size"], order.len()).with_widths(&[3., 1.]).with_selected(selected);
                let output = table
                    .show(&mut *panel, |ui, row, column| {
                        let entry = &entries[order[row]];
                        match (column, entry.dir) {
                            (0, true) => ui.ui_text(ui_format!("[{}]", entry.name)),
                            (0, false) => ui.ui_text(&entry.name),
                            (_, true) => ui.ui_text(""),
                            (_, false) => ui.ui_text(UiBytes(entry.size)),
                        };
                    })
                    .value;
                self.sort = output.sort;
                if let Some(row) = output.clicked {
                    let entry = &entries[order[row]];
                    if !entry.dir || self.folders {
                        self.name = entry.name.clone();
                    }
                }
                if let Some(row) = output.opened {
                    let entry = &entries[order[row]];
                    if entry.dir {
                        go = Some(UiPath::join(&self.dir, &entry.name));
                    } else if !self.folders {
                        chosen = Some(UiPath::join(&self.dir, &entry.name));
                    }
                }
            }
            Err(error) => {
                panel.ui_text(ui_format!("Can't read {}: {}", self.dir, error));
            }
        }
        drop(panel);
        if let Some(dir) = go {
            self.open(dir);
        }
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(UiPath::join("C:/Users", "me"), "C:/Users/me");
        assert_eq!(UiPath::join("/", "home"), "/home");
        assert_eq!(UiPath::parent("C:/Users/me"), Some("C:/Users".to_string()));
        assert_eq!(UiPath::parent("C:/Users"), Some("C:/".to_string()));
        assert_eq!(UiPath::parent("/home"), Some("/".to_string()));
        assert_eq!(UiPath::parent("C:/"), None);
        let parts: Vec<String> = UiPath::parts("C:/Users/me").into_iter().map(|(_, path)| path).collect();
        assert_eq!(parts, ["C:/", "C:/Users", "C:/Users/me"]);
        let parts: Vec<String> = UiPath::parts("/home/me").into_iter().map(|(_, path)| path).collect();
        assert_eq!(parts, ["/", "/home", "/home/me"]);
    }

    #[test]
    fn memory_file_system() {
        let files = UiMemoryFileSystem::new([("/docs/readme.md", "hello"), ("/docs/img/a.png", ""), ("/main.rs", "fn main() {}")]);
        let root = files.read_dir("/").unwrap();
        assert_eq!(root.len(), 2);
        assert!(root.iter().any(|entry| entry.name == "docs" && entry.dir));
        let docs = files.read_dir("/docs").unwrap();
        assert!(docs.iter().any(|entry| entry.name == "readme.md" && entry.size == 5));
        assert!(files.read_dir("/nothing").is_err());
        assert_eq!(files.read_text("/main.rs").unwrap(), "fn main() {}");
        assert_eq!(UiBytes(1536).to_string(), "1.5 KB");
    }
}
