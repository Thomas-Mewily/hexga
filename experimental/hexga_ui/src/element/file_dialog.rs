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

/// Where it was before, to go back and forward: the folders of a file explorer, the pages of a browser...
///
/// The current place is kept by its user: [`Self::visit`] when it goes somewhere new, [`Self::back`] and [`Self::forward`] to
/// go back and forward (buttons), or [`Self::ui_navigate`] for the input of the ui: the buttons `Back` and `Forward` of the mouse,
/// `Alt + Left` and `Alt + Right`, the keys `BrowserBack` and `BrowserForward` ([`UiInput::back`], [`UiInput::forward`]).
///
/// ```ignore
/// if let Some(dir) = history.ui_navigate(ui, &explorer.dir) {
///     explorer.open(dir);
/// }
/// // A folder double clicked:
/// history.visit(explorer.dir.clone());
/// explorer.open(folder);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UiHistory<T> {
    /// Where it was, the last one at the end.
    back: Vec<T>,
    /// Where it went back from, the last one at the end.
    forward: Vec<T>,
}
impl<T> Default for UiHistory<T> {
    fn default() -> Self { Self::new() }
}
impl<T> UiHistory<T> {
    pub const fn new() -> Self { Self { back: Vec::new(), forward: Vec::new() } }
    /// It leaves `from` for somewhere new: it can go back to `from`, and no longer forward.
    pub fn visit(&mut self, from: T) {
        self.back.push(from);
        self.forward.clear();
    }
    pub fn can_go_back(&self) -> bool { !self.back.is_empty() }
    pub fn can_go_forward(&self) -> bool { !self.forward.is_empty() }
    /// Goes back from `current`: where to. `None`: it can't (then `current` isn't kept).
    pub fn back(&mut self, current: T) -> Option<T> {
        let to = self.back.pop()?;
        self.forward.push(current);
        Some(to)
    }
    /// Goes forward from `current`: where to. `None`: it can't (then `current` isn't kept).
    pub fn forward(&mut self, current: T) -> Option<T> {
        let to = self.forward.pop()?;
        self.back.push(current);
        Some(to)
    }
    /// Goes back or forward from `current` with the input of the ui in this frame (see [`UiHistory`]): where to, if it went.
    pub fn ui_navigate<D: UiDrawer>(&mut self, ui: &mut D, current: &T) -> Option<T>
    where
        T: Clone,
    {
        let input = ui.ui_input();
        match (input.back, input.forward) {
            (true, false) if self.can_go_back() => self.back(current.clone()),
            (false, true) if self.can_go_forward() => self.forward(current.clone()),
            _ => None,
        }
    }
}

/// The path of a folder on one line: a breadcrumb, that becomes a text when it is clicked after its parents.
///
/// - Click a folder before the last one to go back to it.
/// - Click the last one, or the space after it, to edit the path as a text (all selected): copy it, or type another one and
///   press `Enter` to go there. `Escape`, or a click out of it, shows the breadcrumb again.
///
/// The text edited is kept by its user, like the one of a [`UiTextInput`]: it is the path again while the breadcrumb is shown.
/// When the path is too long, its first folders are hidden behind `...` (a click goes to the last one hidden).
///
/// ```ignore
/// if let Some(dir) = UiPathBar::new().show(ui, &explorer.dir, &mut address).value {
///     explorer.open(dir);
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiPathBar {
    /// `None`: all the width, as high as a field.
    pub size: Option<UiVec>,
}
impl UiPathBar {
    pub const fn new() -> Self {
        Self { size: None }
    }
    pub const fn with_size(self, size: UiVec) -> Self {
        Self { size: Some(size) }
    }

    /// The folders of `path`, with the path of each one: `("D:", "D:/"), ("Me", "D:/Me")...`, like [`UiPath::parts`] without
    /// allocating.
    fn parts(path: &str) -> impl Iterator<Item = (&str, &str)> + Clone {
        let mut start = 0;
        path.split('/').enumerate().filter_map(move |(i, part)| {
            let end = start + part.len();
            start = end + 1;
            match i {
                0 => Some((if part.is_empty() { "/" } else { part }, &path[..Ord::min(end + 1, path.len())])),
                _ if part.is_empty() => None,
                _ => Some((part, &path[..end])),
            }
        })
    }

    /// Draws the path `dir`, or `text` while it is edited. Gives the folder to go to: a parent clicked in the breadcrumb, or the
    /// text typed (with `/`, without the spaces around it) when `Enter` is pressed: check that it exists before going there.
    pub fn show<D: UiDrawer>(&self, ui: &mut D, dir: &str, text: &mut String) -> UiOutput<Option<String>> {
        let style = ui.ui_style();
        let alloc = ui.ui_alloc(self.size.unwrap_or(UiVec::new(UiFloat::ZERO, style.field.size.y)));
        let (id, rect) = (alloc.id, alloc.rect);
        let current = ui.ui_current();
        let y_up = current.y_up;
        let clip = ui.ui_clip_of(alloc.outer, current.clip);
        // Its elements are in its own container: the ids after it are the same as a text or as a breadcrumb.
        let mut bar = ui.ui_push_container(UiContainer::new(id, alloc.outer, UiAxis::X, y_up, clip));
        // As `ui_id("text")` gives it in the bar.
        let text_id = id.child_hint(UiID::hash_hint(&"text"));
        let mut go = None;
        // Asked at the previous frame: the text takes the focus once it is drawn (a focus on what isn't drawn is removed).
        let asked_id = id.child_hint(UiID::hash_hint(&"asked"));
        if bar.with_ui(|ui| ui.memory.numbers.remove(&asked_id).is_some()) {
            let mut edit = UiTextEdit::new(text_id, text);
            edit.select_all(text);
            bar.with_ui(|ui| {
                ui.memory.focus = Some(text_id);
                ui.memory.edit = Some(edit);
            });
        }

        // The text, while it has the focus.
        if bar.ui_focus() == Some(text_id) {
            bar.ui_id("text").ui_place_next(rect);
            if UiTextInput::new().show(&mut *bar, text).value.submitted {
                go = Some(text.trim().replace('\\', "/"));
                bar.ui_set_focus(None);
            }
            drop(bar);
            return UiOutput::new(go, id, rect);
        }
        if text.as_str() != dir {
            text.clear();
            text.push_str(dir);
        }

        // The breadcrumb: the last folders that fit, with some room after them to click.
        let padding = bar.ui_world(&style.field.padding);
        let size = bar.ui_world(&style.text.body).min(rect.size.y.abs() * 0.8);
        let separator = bar.text_size(">", size).x + padding.x;
        let width = |bar: &D, name: &str| bar.text_size(name, size).x + padding.x * 2.;
        let parts = Self::parts(dir);
        let count = parts.clone().count();
        let dots = width(&*bar, "...") + separator;
        let mut total: float = parts.clone().map(|(name, _)| width(&*bar, name) + separator).sum::<float>() - separator;
        let mut first = 0;
        for (i, (name, _)) in parts.clone().enumerate() {
            if total + if first > 0 { dots } else { 0. } <= rect.size.x - padding.x * 4. || i + 1 >= count {
                break;
            }
            total -= width(&*bar, name) + separator;
            first = i + 1;
        }
        let start = rect.pos.x + padding.x * 0.5;
        let end = start + total + if first > 0 { dots } else { 0. };

        // The space after the folders: a click edits the text.
        let rest = Rect2::new(vec2(end, rect.pos.y), vec2((rect.pos.x + rect.size.x - end).max(0.), rect.size.y));
        let rest_alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&"rest")), outer: rest, rect: rest, clip: bar.ui_clip_of(rest, clip), align: None };
        let rest_interaction = bar.ui_interact(&rest_alloc, UiSense::CLICK);
        bar.ui_cursor_over(&rest_interaction, UiCursor::Text);
        let look = rest_interaction.look;
        bar.ui_paint(|theme, painter, style| theme.field(painter, style, &look, rect, false));
        let mut edit = rest_interaction.is_clicked();

        let inset = Vec2::new(0., rect.size.y.abs() * 0.12);
        let mut x = start;
        let part = |bar: &mut D, x: &mut float, i: usize, name: &str, hint: bool| -> bool {
            let part = Rect2::new(vec2(*x, rect.pos.y), vec2(width(bar, name), rect.size.y)).crop_margin_intersect(inset);
            let alloc = UiAlloc { id: id.child_hint(UiID::hash_hint(&("part", i))), outer: part, rect: part, clip: bar.ui_clip_of(part, clip), align: None };
            let interaction = bar.ui_interact(&alloc, UiSense::CLICK);
            bar.ui_cursor_over(&interaction, if i + 1 == count { UiCursor::Text } else { UiCursor::Pointer });
            if alloc.is_visible() {
                let look = interaction.look;
                let pos = vec2(part.pos.x + padding.x, text_top(&*bar, part.center().y, size, y_up));
                bar.ui_paint(|theme, painter, style| {
                    theme.list_item(painter, style, &look, part, false);
                    match hint {
                        true => theme.hint_text(painter, style, &look, name, pos, size),
                        false => theme.text(painter, style, &look, UiTextKind::Body, name, pos, size),
                    }
                });
            }
            *x += width(bar, name);
            interaction.is_clicked()
        };
        let mut hidden = None;
        for (i, (name, path)) in parts.enumerate() {
            if i + 1 == first {
                hidden = Some(path);
            }
            if i < first {
                continue;
            }
            if i == first && let Some(path) = hidden {
                if part(&mut *bar, &mut x, count, "...", true) {
                    go = Some(path.to_string());
                }
            }
            if i > first || hidden.is_some() {
                let pos = vec2(x + padding.x * 0.5, text_top(&*bar, rect.center().y, size, y_up));
                bar.ui_paint(|theme, painter, style| theme.hint_text(painter, style, &look, ">", pos, size));
                x += separator;
            }
            if part(&mut *bar, &mut x, i, name, false) {
                match i + 1 == count {
                    true => edit = true,
                    false => go = Some(path.to_string()),
                }
            }
        }

        if edit {
            bar.with_ui(|ui| ui.memory.numbers.insert(asked_id, 1.));
        }
        drop(bar);
        UiOutput::new(go, id, rect)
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

/// Chooses a file or a folder of a [`UiFileSystem`], drawn in the ui: the path ([`UiPathBar`]: click a parent to go back to
/// it, or after it to type another one), the files of the folder (sorted by a click on a column), and the name of the file. A
/// double click opens a folder, or chooses a file. It goes back and forward in
/// the folders it went in ([`UiHistory`]): with its buttons `<` and `>`, the buttons `Back` and `Forward` of the mouse, `Alt + Left`
/// and `Alt + Right`. Keep it from one frame to the next.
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
    /// The folders it went in before, to go back and forward.
    pub history: UiHistory<String>,
    /// The path edited as a text ([`UiPathBar`]).
    address: String,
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

    /// Goes in the folder `dir`: it can go back to the one before ([`Self::history`]).
    pub fn open(&mut self, dir: impl Into<String>) {
        let dir = dir.into();
        if dir != self.dir {
            self.history.visit(std::mem::take(&mut self.dir));
        }
        self.go(dir);
    }
    /// Goes in the folder `dir`, without changing the history.
    fn go(&mut self, dir: String) {
        self.dir = dir;
        self.entries = None;
        self.name.clear();
    }

    /// Draws it in the next space of this size: gives the path chosen, in the frame it was.
    pub fn show<D: UiDrawer, F: UiFileSystem + ?Sized>(&mut self, ui: &mut D, files: &F, size: UiVec) -> Option<String> {
        if let Some(dir) = self.history.ui_navigate(ui, &self.dir) {
            self.go(dir);
        }
        // Back or forward with its buttons: after the frame, the history is borrowed by them.
        let mut moved = None;
        let entries = self.entries.get_or_insert_with(|| {
            files.read_dir(&self.dir).map(|mut entries| {
                entries.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
                entries
            })
        });
        let mut chosen = None;
        let mut go = None;
        let mut panel = ui.ui_panel(size, UiSeparatorAxis::Y);
        // A row as high as a button or a field (the path), with their margin. A button fills a row: it is given a size.
        let style = panel.ui_style();
        let button = UiButton::new(UiText::new("A")).ui_size(&mut *panel);
        let margin = panel.ui_world(&style.margin.y) * style.margin_coef;
        let line = panel.ui_world(&button).y.max(panel.ui_world(&style.field.size.y));
        let height = UiFloat::value(line + margin * 2.);
        let padding = panel.ui_world(&style.button.padding).x;
        // The path.
        {
            let mut row = panel.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
            let arrow = UiVec::new(UiFloat::value(row.ui_text_size("<", UiTextKind::Body).x + padding * 2.), UiFloat::ZERO);
            row.ui_set_next_size(arrow);
            if row.ui_enable(self.history.can_go_back(), UiButton::new(UiText::new("<"))).is_some_and(|button| button.is_clicked()) {
                moved = Some(true);
            }
            row.ui_set_next_size(arrow);
            if row.ui_enable(self.history.can_go_forward(), UiButton::new(UiText::new(">"))).is_some_and(|button| button.is_clicked()) {
                moved = Some(false);
            }
            let up = row.ui_text_size("Up", UiTextKind::Body).x + padding * 2.;
            if let Some(parent) = UiPath::parent(&self.dir)
                && row.ui_set_next_size(UiVec::new(UiFloat::value(up), UiFloat::ZERO)).ui_button("Up").is_clicked()
            {
                go = Some(parent);
            }
            // A parent clicked, or a folder typed.
            if let Some(dir) = UiPathBar::new().show(&mut *row, &self.dir, &mut self.address).value
                && files.read_dir(&dir).is_ok()
            {
                go = Some(dir);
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
        let moved = match moved {
            Some(true) => self.history.back(self.dir.clone()),
            Some(false) => self.history.forward(self.dir.clone()),
            None => None,
        };
        if let Some(dir) = moved {
            self.go(dir);
        } else if let Some(dir) = go {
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
    fn the_path_bar_has_the_parts_of_the_path() {
        for path in ["D:/Me/Dev", "D:/", "/home/me", "/", "docs/levels", "C:/Users/"] {
            let parts: Vec<(String, String)> = UiPathBar::parts(path).map(|(name, path)| (name.to_string(), path.to_string())).collect();
            assert_eq!(parts, UiPath::parts(path), "{path}");
        }
    }

    #[test]
    fn the_history_goes_back_and_forward() {
        let mut history = UiHistory::new();
        assert_eq!(history.back("/"), None);
        // `/` -> `/a` -> `/a/b`.
        history.visit("/");
        history.visit("/a");
        assert_eq!(history.back("/a/b"), Some("/a"));
        assert_eq!(history.back("/a"), Some("/"));
        assert!(!history.can_go_back());
        assert_eq!(history.forward("/"), Some("/a"));
        // Somewhere new: no longer forward.
        history.visit("/a");
        assert!(!history.can_go_forward());
        assert_eq!(history.back("/c"), Some("/a"));

        let mut dialog = UiFileDialog::new("/");
        dialog.open("/docs");
        dialog.open("/docs");
        assert_eq!(dialog.history.back(dialog.dir.clone()), Some("/".to_string()));
        assert!(!dialog.history.can_go_back());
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
