//! A simple file explorer made with `hexga_ui`: the path of the folder, the places, the files of the folder in a table sorted
//! by a click on a column, a preview of the file chosen (its text or its image), a status bar and a context menu.
//!
//! It reads the disk from the folder it was run in ([`UiStdFileSystem`]), and files in memory on the web
//! ([`UiMemoryFileSystem`]).
//!
//! - The path ([`UiPathBar`]): click a folder to go back to it. Click the last one, or after it, to edit the path as a text:
//!   copy it (`Ctrl + C`), or type another one and press `Enter` to go there (`Escape` to cancel).
//! - Before it, the icons: refresh the folder, and search in it.
//! - Double click a folder to open it, a file to open it with its app ([`Native::open`]).
//! - Click a file to preview it: the text of a text file (`.txt`, `.md`, `.rs`, `.toml`, `.json`...), an image (`.png`, `.jpg`,
//!   `.bmp`, `.webp`, `.ico`), nothing for the others.
//! - Back and forward in the folders ([`UiHistory`]): the buttons `Back` and `Forward` of the mouse, `Alt + Left` and
//!   `Alt + Right`.
//! - Click the name of the file chosen with the right button for its context menu: open it, show it in its folder, copy its path.
//!
//! Run with `cargo run -p hexga_ui --example file_explorer`
use hexga_engine::prelude::*;

/// The disk, from the folder it was run in.
#[cfg(not(target_arch = "wasm32"))]
fn file_system() -> (UiStdFileSystem, String) {
    let dir = std::env::current_dir().map(|dir| dir.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| "/".to_string());
    (UiStdFileSystem, dir)
}
/// No disk on the web: files in memory.
#[cfg(target_arch = "wasm32")]
fn file_system() -> (UiMemoryFileSystem, String) {
    let files = UiMemoryFileSystem::new([
        ("/hexga/README.md", "# Hexga\n\nA game engine in Rust.\n"),
        ("/hexga/Cargo.toml", "[workspace]\nmembers = [\"hexga_ui\"]\n"),
        ("/hexga/hexga_ui/src/lib.rs", "//! An immediate user interface.\npub mod prelude;\n"),
        ("/hexga/hexga_ui/examples/file_explorer.rs", "//! A simple file explorer.\nfn main() {}\n"),
        ("/hexga/assets/levels/level_1.txt", "#######\n#  @  #\n#######\n"),
        ("/hexga/assets/levels/level_2.txt", "#########\n# @   $ #\n#########\n"),
        ("/hexga/assets/readme.txt", "The assets of the game.\n"),
    ]);
    (files, "/hexga".to_string())
}

const ACTIONS: &[UiMenuItem] = &[
    UiMenuItem::new("Open"),
    UiMenuItem::new("Show in its folder"),
    UiMenuItem::SEPARATOR,
    UiMenuItem::new("Copy the path"),
    UiMenuItem::new("Copy the name"),
    UiMenuItem::SEPARATOR,
    UiMenuItem::new("Close the preview"),
];

/// The extensions of the files previewed as a text, as some code, as an image. A file without one (`README`, `.gitignore`...)
/// is previewed as a text, if it is one.
const TEXTS: &[&str] = &["txt", "md", "toml", "json", "ron", "yaml", "yml", "csv", "log", "ini", "cfg", "xml", "html", "css", "svg", "lock", "gitignore"];
const CODES: &[&str] = &["rs", "wgsl", "glsl", "c", "h", "cpp", "hpp", "cs", "js", "ts", "py", "lua", "java", "go", "sh", "ps1", "bat"];
const IMAGES: &[&str] = &["png", "jpg", "jpeg", "bmp", "webp", "ico"];

/// The preview of the file chosen.
enum Preview {
    /// Its text, and if it is some code.
    Text(String, bool),
    Image(Texture),
    /// Why there is none.
    Nothing(String),
}

/// What is shown: the folder, its entries, the file chosen.
struct Explorer {
    dir: String,
    entries: Result<Vec<UiFileEntry>, String>,
    chosen: Option<String>,
    preview: Preview,
}
impl Explorer {
    fn open(&mut self, files: &impl UiFileSystem, dir: String) {
        self.entries = files.read_dir(&dir);
        self.dir = dir;
        self.chosen = None;
    }
    fn path(&self, name: &str) -> String {
        UiPath::join(&self.dir, name)
    }
    fn choose(&mut self, files: &impl UiFileSystem, entry: &UiFileEntry) {
        let path = self.path(&entry.name);
        let extension = match entry.name.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => Some(extension),
            _ => None,
        };
        let is = |list: &[&str]| extension.is_none_or(|extension| list.iter().any(|known| extension.eq_ignore_ascii_case(known)));
        self.preview = match entry.size {
            _ if extension.is_some() && is(IMAGES) => match Texture::load(&path) {
                Ok(texture) => Preview::Image(texture),
                Err(error) => Preview::Nothing(format!("Can't read the image: {error}")),
            },
            _ if !is(TEXTS) && !is(CODES) => Preview::Nothing(format!("No preview for the {}", kind(entry).to_lowercase())),
            0..=262_144 => match files.read_text(&path) {
                Ok(text) => Preview::Text(text, extension.is_some() && is(CODES)),
                Err(error) => Preview::Nothing(format!("Can't read the text: {error}")),
            },
            _ => Preview::Nothing(format!("Too big to show: {}", UiBytes(entry.size))),
        };
        self.chosen = Some(entry.name.clone());
    }
}

/// The kind of a file, from its extension.
fn kind(entry: &UiFileEntry) -> String {
    match entry.name.rsplit_once('.') {
        _ if entry.dir => "Folder".to_string(),
        Some((_, extension)) if !extension.is_empty() => format!("{} file", extension.to_uppercase()),
        _ => "File".to_string(),
    }
}

/// An icon drawn with lines, as the content of a button: as high as a text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Icon {
    /// A circle with an arrow.
    Refresh,
    /// A magnifying glass.
    Search,
}
impl Drawable<Draw> for Icon {
    type Output = ();
    fn draw_in(&self, ui: &mut Draw) {
        let size = self.ui_size(ui);
        let rect = ui.ui_alloc(size).rect;
        // Toward the bottom of the screen.
        let down = if ui.ui_y_up() { -1. } else { 1. };
        let icon = *self;
        ui.ui_paint(|_, painter, style| {
            let (center, radius) = (rect.center(), rect.size.x.abs().min(rect.size.y.abs()) * 0.38);
            let thickness = painter.paint_world(style.line) * 1.5;
            let color = style.color.text;
            let mut circle = [Vec2::ZERO; 20];
            match icon {
                Icon::Refresh => {
                    // Most of a circle, and the head of its arrow at its end, along it.
                    let (from, to) = (0.15, 0.95);
                    for (i, point) in circle.iter_mut().enumerate() {
                        *point = center + (from + (to - from) * i as float / 19.).turn().to_vec2(radius * 0.85);
                    }
                    painter.paint_polyline(&circle, false, thickness, color);
                    let end = circle[19];
                    let (along, out) = ((to + 0.25).turn().to_vec2(radius * 0.5), to.turn().to_vec2(radius * 0.4));
                    painter.paint_triangle(end + along, end + out, end - out, color);
                }
                Icon::Search => {
                    // The glass in the top left, the handle toward the bottom right.
                    let glass = center + vec2(-1., -down) * radius * 0.25;
                    for (i, point) in circle.iter_mut().enumerate() {
                        *point = glass + (i as float / 20.).turn().to_vec2(radius * 0.6);
                    }
                    painter.paint_polyline(&circle, true, thickness, color);
                    let handle = vec2(1., down) * radius * 0.42;
                    painter.paint_line(glass + handle, glass + handle * 2.4, thickness * 1.4, color);
                }
            }
        });
    }
}
impl UiElement<Draw> for Icon {
    fn ui_size(&self, ui: &mut Draw) -> UiVec {
        UiVec::splat(ui.ui_style().text.body)
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: file explorer".to_string());
    let m = UiFloat::monitor_min;
    let (files, start) = file_system();
    let mut explorer = Explorer { dir: String::new(), entries: Ok(Vec::new()), chosen: None, preview: Preview::Nothing(String::new()) };
    explorer.open(&files, start.clone());
    let mut history: UiHistory<String> = UiHistory::new();
    // The path, as a text: kept while it is edited.
    let mut address = String::new();
    let (mut search, mut searching, mut focus_search) = (String::new(), false, false);
    let mut sort: Option<(usize, bool)> = None;
    // The places: where it started, the root of its disk, the downloads.
    let root = UiPath::parts(&start).into_iter().next();
    let downloads = Native.download_dir().map(|dir| dir.to_string_lossy().replace('\\', "/"));

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        // Darker than the panels: they are apart.
        ui.ui_root().with_color(Color::rgba(0.0005, 0.0006, 0.001, 1.)).draw();
        // Changed after the frame: the entries are borrowed while they are drawn.
        let mut go_to: Option<String> = None;
        let mut chose: Option<UiFileEntry> = None;
        let mut open: Option<String> = None;
        let mut reveal: Option<String> = None;
        // Back and forward with the mouse or the keyboard.
        let moved = history.ui_navigate(&mut *ui, &explorer.dir);
        let icon = UiVec::new(m(0.05), UiFloat::ZERO);

        // The icons, then the path.
        {
            let mut top = ui.ui_bar(false);
            if top.ui_set_next_size(icon).ui_add(UiButton::new(Icon::Refresh)).is_clicked() {
                explorer.entries = files.read_dir(&explorer.dir);
            }
            if top.ui_set_next_size(icon).ui_add(UiButton::new(Icon::Search)).is_clicked() {
                searching = !searching;
                focus_search = searching;
                search.clear();
            }
            if searching {
                top.ui_id("search");
                if std::mem::take(&mut focus_search) {
                    let id = top.ui_next_id();
                    top.ui_set_focus(Some(id));
                }
                top.ui_set_next_size(UiVec::new(m(0.3), UiFloat::ZERO));
                let edited = UiTextInput::search().with_placeholder("Search in the folder").show(&mut *top, &mut search).value;
                // Closed when it is left empty.
                searching = edited.focused || !search.is_empty();
            }
            if let Some(dir) = UiPathBar::new().show(&mut *top, &explorer.dir, &mut address).value {
                match files.read_dir(&dir) {
                    Ok(_) => go_to = Some(dir),
                    Err(error) => {
                        top.ui_toast(ui_format!("Can't open {dir}: {error}"));
                    }
                }
            }
        }

        // The status bar, at the end.
        let entries: &[UiFileEntry] = explorer.entries.as_deref().unwrap_or_default();
        {
            let mut status = ui.ui_bar(true);
            let folders = entries.iter().filter(|entry| entry.dir).count();
            let size: u64 = entries.iter().map(|entry| entry.size).sum();
            status.ui_add(UiText::caption(ui_format!("{folders} folders, {} files, {}", entries.len() - folders, UiBytes(size))));
            if let Some(chosen) = &explorer.chosen {
                status.ui_at_end().ui_add(UiText::caption(ui_format!("{chosen}")));
            }
        }

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        // The places.
        {
            let mut places = columns.ui_panel(UiVec::new(m(0.2), UiFloat::ZERO), UiSeparatorAxis::Y);
            places.ui_title("Places");
            if places.ui_button("Start").is_clicked() {
                go_to = Some(start.clone());
            }
            if let Some((name, path)) = &root
                && places.ui_button(name.as_str()).is_clicked()
            {
                go_to = Some(path.clone());
            }
            if let Some(downloads) = &downloads
                && places.ui_button("Downloads").is_clicked()
            {
                go_to = Some(downloads.clone());
            }
        }

        // The files of the folder.
        {
            let mut list = columns.ui_panel(UiVec::new(m(0.75), UiFloat::ZERO), UiSeparatorAxis::Y);
            if let Err(error) = &explorer.entries {
                list.ui_add(UiText::new(ui_format!("Can't read the folder: {error}")));
            }
            // Filtered by the search, sorted by the column chosen (the folders first, by name, at first).
            let search = search.to_lowercase();
            let mut rows: Vec<&UiFileEntry> = entries.iter().filter(|entry| str::contains(&entry.name.to_lowercase(), search.as_str())).collect();
            match sort {
                Some((column, ascending)) => {
                    rows.sort_by(|a, b| match column {
                        0 => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                        1 => a.size.cmp(&b.size),
                        _ => kind(a).cmp(&kind(b)),
                    });
                    if !ascending {
                        rows.reverse();
                    }
                }
                None => rows.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
            }
            let selected = rows.iter().position(|entry| Some(&entry.name) == explorer.chosen.as_ref());
            let table = UiTable::new(&["Name", "Size", "Kind"], rows.len()).with_selected(selected).with_widths(&[0.55, 0.2, 0.25]);
            let output = table.show(&mut *list, |ui, row, column| {
                let entry = rows[row];
                match column {
                    0 if entry.dir => ui.ui_text(ui_format!("{}/", entry.name)),
                    0 => ui.ui_text(entry.name.as_str()),
                    1 if entry.dir => ui.ui_text(""),
                    1 => ui.ui_text(UiBytes(entry.size)),
                    _ => ui.ui_text(kind(entry)),
                };
            });
            sort = output.value.sort;
            if let Some(row) = output.value.opened {
                match rows[row].dir {
                    true => go_to = Some(explorer.path(&rows[row].name)),
                    false => open = Some(explorer.path(&rows[row].name)),
                }
            } else if let Some(row) = output.value.clicked {
                chose = Some(rows[row].clone());
            }
        }

        // The preview.
        {
            let mut preview = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            match explorer.chosen.clone() {
                Some(name) => {
                    let path = explorer.path(&name);
                    let title = preview.ui_button(name.as_str());
                    match preview.ui_context_menu(&title.value, ACTIONS).map(|item| item.label) {
                        Some("Open") => open = Some(path.clone()),
                        Some("Show in its folder") => reveal = Some(path.clone()),
                        Some("Copy the path") => {
                            preview.ui_set_clipboard(path.clone());
                            preview.ui_toast("Path copied");
                        }
                        Some("Copy the name") => {
                            preview.ui_set_clipboard(name.clone());
                            preview.ui_toast("Name copied");
                        }
                        Some(_) => explorer.chosen = None,
                        None => {}
                    }
                    match &mut explorer.preview {
                        Preview::Text(text, code) => {
                            let input = if *code { UiTextInput::code(30) } else { UiTextInput::multiline(30) };
                            preview.ui_set_next_size(UiVec::ZERO);
                            input.with_read_only(true).show(&mut *preview, text);
                        }
                        Preview::Image(texture) => {
                            preview.ui_add(UiText::caption(ui_format!("{} x {} pixels", texture.size().x, texture.size().y)));
                            preview.ui_add(UiImage::new(&*texture, UiVec::ZERO).with_aspect(texture.size().to_float()));
                        }
                        Preview::Nothing(why) => {
                            preview.ui_add(UiText::caption(why.as_str()));
                        }
                    }
                }
                None => {
                    preview.ui_title("Preview");
                    preview.ui_add(UiText::caption("Click a file to preview it."));
                    preview.ui_add(UiText::caption("Double click it to open it."));
                }
            }
        }
        drop(columns);

        if let Some(dir) = moved {
            explorer.open(&files, dir);
        } else if let Some(dir) = go_to {
            if dir != explorer.dir {
                history.visit(explorer.dir.clone());
            }
            explorer.open(&files, dir);
        } else if let Some(entry) = chose {
            match entry.dir {
                true => explorer.chosen = Some(entry.name),
                false => explorer.choose(&files, &entry),
            }
        }
        // With the app of the platform for it: an image in the image viewer, a text in the text editor...
        if let Some(path) = open
            && let Err(error) = Native.open(&path)
        {
            ui.ui_toast(ui_format!("Can't open {path}: {error}"));
        }
        if let Some(path) = reveal
            && let Err(error) = Native.reveal(&path)
        {
            ui.ui_toast(ui_format!("Can't show {path}: {error}"));
        }
    }
}
