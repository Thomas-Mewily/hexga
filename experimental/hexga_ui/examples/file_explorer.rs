//! A simple file explorer made with `hexga_ui`: a toolbar with a search, a breadcrumb of the path, the places, the files of
//! the folder in a table sorted by a click on a column, a preview of the text of the file chosen, a status bar, a context menu
//! and a "Save as" window with a [`UiFileDialog`].
//!
//! It reads the disk from the folder it was run in ([`UiStdFileSystem`]), and files in memory on the web
//! ([`UiMemoryFileSystem`]).
//!
//! - Double click a folder to open it, click a file to see its text.
//! - Click a part of the path to go back to it.
//! - Click the name of the file chosen with the right button for its context menu.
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

const ACTIONS: &[UiMenuItem] = &[UiMenuItem::new("Copy the path"), UiMenuItem::new("Copy the name"), UiMenuItem::SEPARATOR, UiMenuItem::new("Close the preview")];

/// What is shown: the folder, its entries, the file chosen.
struct Explorer {
    dir: String,
    entries: Result<Vec<UiFileEntry>, String>,
    chosen: Option<String>,
    preview: String,
}
impl Explorer {
    fn open(&mut self, files: &impl UiFileSystem, dir: String) {
        self.entries = files.read_dir(&dir);
        self.dir = dir;
        self.chosen = None;
        self.preview.clear();
    }
    fn choose(&mut self, files: &impl UiFileSystem, entry: &UiFileEntry) {
        let path = UiPath::join(&self.dir, &entry.name);
        self.preview = match entry.size {
            0..=262_144 => files.read_text(&path).unwrap_or_else(|error| format!("({error})")),
            _ => format!("(Too big to show: {})", UiBytes(entry.size)),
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

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: file explorer".to_string());
    let m = UiFloat::monitor_min;
    let (files, start) = file_system();
    let mut explorer = Explorer { dir: String::new(), entries: Ok(Vec::new()), chosen: None, preview: String::new() };
    explorer.open(&files, start.clone());
    let mut search = String::new();
    let mut sort: Option<(usize, bool)> = None;
    let mut save = false;
    let mut dialog = UiFileDialog::new(start.clone()).with_action("Save");

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        // Changed after the frame: the entries are borrowed while they are drawn.
        let mut go_to: Option<String> = None;
        let mut chose: Option<UiFileEntry> = None;
        {
            let mut page = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let button = UiVec::new(m(0.1), UiFloat::ZERO);

            // The toolbar.
            {
                let mut tools = page.ui_bar(false);
                let parent = UiPath::parent(&explorer.dir);
                if tools.ui_set_next_size(button).ui_enable(parent.is_some(), UiButton::new(UiText::new("Up"))).is_some_and(|up| up.is_clicked()) {
                    go_to = parent;
                }
                if tools.ui_set_next_size(UiVec::new(m(0.13), UiFloat::ZERO)).ui_button("Refresh").is_clicked() {
                    go_to = Some(explorer.dir.clone());
                }
                if tools.ui_set_next_size(UiVec::new(m(0.14), UiFloat::ZERO)).ui_button("Save as...").is_clicked() {
                    dialog.open(explorer.dir.clone());
                    save = true;
                }
                tools.ui_set_next_size(UiVec::ZERO);
                UiTextInput::search().with_placeholder("Search in the folder").show(&mut *tools, &mut search);
            }
            // The path.
            let parts = UiPath::parts(&explorer.dir);
            let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
            if let Some(back) = page.ui_breadcrumb(&names).value {
                go_to = Some(parts[back].1.clone());
            }

            // The status bar, at the end.
            let entries: &[UiFileEntry] = explorer.entries.as_deref().unwrap_or_default();
            {
                let mut status = page.ui_bar(true);
                let folders = entries.iter().filter(|entry| entry.dir).count();
                let size: u64 = entries.iter().map(|entry| entry.size).sum();
                status.ui_add(UiText::caption(ui_format!("{folders} folders, {} files, {}", entries.len() - folders, UiBytes(size))));
                if let Some(chosen) = &explorer.chosen {
                    status.ui_at_end().ui_add(UiText::caption(ui_format!("{chosen}")));
                }
            }

            let mut columns = page.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            // The places.
            {
                let mut places = columns.ui_panel(UiVec::new(m(0.25), UiFloat::ZERO), UiSeparatorAxis::Y);
                places.ui_title("Places");
                if places.ui_button("Start").is_clicked() {
                    go_to = Some(start.clone());
                }
                if let Some((root, path)) = UiPath::parts(&start).into_iter().next()
                    && places.ui_button(root.as_str()).is_clicked()
                {
                    go_to = Some(path);
                }
                places.ui_title("Folders");
                let mut folders = places.ui_scroll_area(UiVec::ZERO);
                for entry in entries.iter().filter(|entry| entry.dir) {
                    folders.ui_id(&entry.name);
                    if folders.ui_add(UiButton::new(UiText::caption(entry.name.as_str()))).is_clicked() {
                        go_to = Some(UiPath::join(&explorer.dir, &entry.name));
                    }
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
                if let Some(row) = output.value.opened
                    && rows[row].dir
                {
                    go_to = Some(UiPath::join(&explorer.dir, &rows[row].name));
                } else if let Some(row) = output.value.clicked {
                    chose = Some(rows[row].clone());
                }
            }

            // The preview.
            let mut preview = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            match explorer.chosen.clone() {
                Some(name) => {
                    let title = preview.ui_button(name.as_str());
                    match preview.ui_context_menu(&title.value, ACTIONS).map(|item| item.label) {
                        Some("Copy the path") => {
                            preview.ui_set_clipboard(UiPath::join(&explorer.dir, &name));
                            preview.ui_toast("Path copied");
                        }
                        Some("Copy the name") => {
                            preview.ui_set_clipboard(name.clone());
                            preview.ui_toast("Name copied");
                        }
                        Some(_) => explorer.chosen = None,
                        None => {}
                    }
                    let code = name.ends_with(".rs");
                    let input = if code { UiTextInput::code(30) } else { UiTextInput::multiline(30) };
                    preview.ui_set_next_size(UiVec::ZERO);
                    input.with_read_only(true).show(&mut *preview, &mut explorer.preview);
                }
                None => {
                    preview.ui_title("Preview");
                    preview.ui_add(UiText::caption("Click a file to see its text"));
                }
            }
        }
        if let Some(dir) = go_to {
            explorer.open(&files, dir);
        } else if let Some(entry) = chose {
            if entry.dir {
                explorer.chosen = Some(entry.name);
                explorer.preview.clear();
            } else {
                explorer.choose(&files, &entry);
            }
        }

        // Over the rest: drawn last.
        if save {
            ui.ui_dim(0.7);
            let window = UiWindow::new(UiText::title("Save as")).with_align(UiAlign::CENTER).with_size(UiVec::new(m(0.9), m(0.6)));
            if let Some(mut content) = ui.ui_window(&window, &mut save)
                && let Some(path) = dialog.show(&mut *content, &files, UiVec::ZERO)
            {
                content.ui_toast(ui_format!("Saved as {path} (not really)"));
                save = false;
            }
        }
    }
}
