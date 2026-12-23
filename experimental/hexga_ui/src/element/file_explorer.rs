use super::*;
use hexga_io::{FileKind, FileSystemRead, FileSystemWrite};

/// Adapts any Hexga filesystem to the existing file dialog, including memory, embedded, scoped and sandboxed filesystems.
/// Operations use exact paths (`*_at`), so choosing `notes` never silently resolves to `notes.txt`.
pub struct UiFs<'a, F: ?Sized>(pub &'a F);
impl<F: FileSystemRead + ?Sized> UiFileSystem for UiFs<'_, F> {
    fn read_dir(&self, dir: &str) -> Result<Vec<UiFileEntry>, String> {
        let mut entries = Vec::new();
        for path in self.0.read_dir_at(dir).map_err(|e| e.to_string())? {
            let path = path.map_err(|e| e.to_string())?;
            let metadata = self.0.metadata_at(&path).map_err(|e| e.to_string())?;
            let kind = if metadata.file_type() == Some(FileKind::Symlink) {
                let resolved = self.0.canonicalize_at(&path).map_err(|e| e.to_string())?;
                self.0.file_type_at(resolved).map_err(|e| e.to_string())?
            } else {
                metadata.file_type()
            };
            let Some(name) = path.file_name() else { continue; };
            entries.push(UiFileEntry { name: name.to_string_lossy().into_owned(), dir: kind == Some(FileKind::Dir), size: metadata.len() });
        }
        Ok(entries)
    }
    fn read_text(&self, path: &str) -> Result<String, String> {
        let bytes = self.0.read_bytes_at(path).map_err(|e| e.to_string())?;
        String::from_utf8(bytes.into_owned()).map_err(|e| e.to_string())
    }
}

/// Persistent file explorer with a browser, text preview/editor and optional write controls.
/// `show` requires only [`FileSystemRead`]; `show_writable` adds save, new-file and folder creation through [`FileSystemWrite`].
/// It never falls back to the host filesystem. File errors are displayed and returned by the operation methods.
#[derive(Clone, Debug)]
pub struct UiFileExplorer {
    pub browser: UiFileDialog,
    pub path: String,
    pub text: String,
    pub error: Option<String>,
    pub dirty: bool,
    /// Maximum text preview size, in bytes. Larger files can still be selected.
    pub preview_limit: usize,
    folder_name: String,
    loaded: bool,
    /// A chosen file waiting for unsaved edits to be saved or explicitly discarded.
    pending: Option<String>,
}
impl UiFileExplorer {
    pub fn new(dir: impl Into<String>) -> Self {
        Self { browser: UiFileDialog::new(dir), path: String::new(), text: String::new(), error: None, dirty: false,
            preview_limit: 262_144, folder_name: String::new(), loaded: false, pending: None }
    }
    pub fn refresh(&mut self) { self.browser.refresh(); }

    /// Loads a bounded UTF-8 preview; errors leave the current document intact.
    pub fn open<F: FileSystemRead + ?Sized>(&mut self, files: &F, path: impl Into<String>) -> Result<(), String> {
        use std::io::Read;
        let path = path.into();
        let result = (|| {
            let file = files.read_file_at(&path).map_err(|e| e.to_string())?;
            let mut bytes = Vec::new();
            file.take(self.preview_limit.saturating_add(1) as u64).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            if bytes.len() > self.preview_limit { return Err("File is too large for the text preview".to_string()); }
            String::from_utf8(bytes).map_err(|_| "This file is not UTF-8 text".to_string())
        })();
        match result {
            Ok(text) => {
                self.path = path;
                self.text = text;
                self.loaded = true;
                self.dirty = false;
                self.error = None;
                Ok(())
            }
            Err(error) => { self.error = Some(error.clone()); Err(error) }
        }
    }
    /// Writes the editor to the exact path shown, then refreshes the browser.
    pub fn save<F: FileSystemWrite + ?Sized>(&mut self, files: &F) -> Result<(), String> {
        if !self.loaded || self.path.trim().is_empty() { return self.fail("Choose a file name before saving"); }
        match files.write_bytes_at(&self.path, self.text.as_bytes().to_vec()) {
            Ok(()) => { self.dirty = false; self.error = None; self.refresh(); Ok(()) }
            Err(error) => self.fail(&error.to_string()),
        }
    }
    /// Creates a child folder without replacing an existing file.
    pub fn create_folder<F: FileSystemWrite + ?Sized>(&mut self, files: &F, name: &str) -> Result<(), String> {
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return self.fail("Enter a single folder name");
        }
        let path = UiPath::join(&self.browser.dir, name);
        if files.exist_at(&path) { return self.fail("That path already exists"); }
        match files.create_dir(path) {
            Ok(()) => { self.error = None; self.refresh(); Ok(()) }
            Err(error) => self.fail(&error.to_string()),
        }
    }
    fn fail(&mut self, message: &str) -> Result<(), String> {
        self.error = Some(message.to_string());
        Err(message.to_string())
    }
    /// A browser and read-only text preview. Returns the file opened in this frame.
    pub fn show<D: UiDrawer, F: FileSystemRead + ?Sized>(&mut self, ui: &mut D, files: &F, size: UiVec) -> Option<String> {
        self.show_inner(ui, files, size, None)
    }
    /// A browser and text editor, with write controls. The backend decides which operations it permits.
    pub fn show_writable<D: UiDrawer>(&mut self, ui: &mut D, files: &dyn hexga_io::FileSystemDynWrite, size: UiVec) -> Option<String> {
        self.show_inner(ui, files, size, Some(files))
    }
    fn show_inner<D: UiDrawer, F: FileSystemRead + ?Sized>(&mut self, ui: &mut D, files: &F, size: UiVec, writer: Option<&dyn hexga_io::FileSystemDynWrite>) -> Option<String> {
        let mut area = ui.ui_container(size, UiSeparatorAxis::X);
        let width = area.rect().size.x * 0.48;
        let chosen = self.browser.show(&mut *area, &UiFs(files), UiVec::new(UiFloat::value(width), UiFloat::ZERO));
        let mut opened = None;
        if let Some(path) = chosen {
            if self.dirty { self.pending = Some(path); }
            else if self.open(files, path.clone()).is_ok() { opened = Some(path); }
        }
        let mut panel = area.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title(if writer.is_some() { "Text editor" } else { "Preview" });
        if let Some(writer) = writer {
            panel.ui_text_input(&mut self.path);
            let mut toolbar = panel.ui_bar(false);
            let half = toolbar.rect().size.x * 0.45;
            toolbar.ui_set_next_size(UiVec::new(UiFloat::value(half), UiFloat::ZERO));
            if toolbar.ui_enable(self.loaded, UiButton::new(UiText::new("Save"))).is_some_and(|b| b.is_clicked()) { let _ = self.save(writer); }
            if toolbar.ui_enable(!self.dirty, UiButton::new(UiText::new("New file"))).is_some_and(|b| b.is_clicked()) {
                self.path = UiPath::join(&self.browser.dir, "untitled.txt");
                self.text.clear();
                self.loaded = true;
                self.dirty = true;
            }
            drop(toolbar);
            panel.ui_text_input(&mut self.folder_name);
            if panel.ui_button("Create folder").is_clicked() {
                let name = self.folder_name.clone();
                if self.create_folder(writer, &name).is_ok() { self.folder_name.clear(); }
            }
        } else {
            panel.ui_text(&self.path);
        }
        if self.pending.is_some() {
            panel.ui_text("Unsaved edits. Save first or discard to open the selected file.");
            if panel.ui_button(if self.dirty { "Discard edits and open" } else { "Open selected file" }).is_clicked() {
                if let Some(path) = self.pending.take() {
                    if self.open(files, path.clone()).is_ok() { opened = Some(path); }
                }
            }
            if panel.ui_button("Keep editing").is_clicked() { self.pending = None; }
        }
        if panel.ui_button("Refresh files").is_clicked() { self.refresh(); }
        if let Some(error) = &self.error { panel.ui_text(error); }
        if self.dirty { panel.ui_text("Modified"); }
        let edited = UiTextInput::multiline(12).with_read_only(writer.is_none() || !self.loaded).with_size(UiVec::ZERO).show(&mut *panel, &mut self.text);
        self.dirty |= edited.value.changed;
        opened
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexga_io::FsMemory;
    #[test]
    fn explorer_reads_and_writes_the_supplied_filesystem() {
        let files = FsMemory::default();
        files.write_bytes_at("/demo/notes.txt", b"hello".as_slice()).unwrap();
        let entries = UiFs(&files).read_dir("/demo").unwrap();
        assert_eq!(entries[0].name, "notes.txt");
        let mut explorer = UiFileExplorer::new("/demo");
        explorer.open(&files, "/demo/notes.txt").unwrap();
        assert_eq!(explorer.text, "hello");
        explorer.text = "edited".to_string();
        explorer.save(&files).unwrap();
        assert_eq!(files.read_bytes_at("/demo/notes.txt").unwrap().as_ref(), b"edited");
        explorer.create_folder(&files, "subfolder").unwrap();
        assert!(files.exist_at("/demo/subfolder"));
        assert!(explorer.create_folder(&files, "notes.txt").is_err());
        assert_eq!(files.read_bytes_at("/demo/notes.txt").unwrap().as_ref(), b"edited");
        assert!(explorer.create_folder(&files, "../escape").is_err());
    }
    #[test]
    fn bad_previews_do_not_replace_the_current_document() {
        let files = FsMemory::default();
        files.write_bytes_at("/good", b"ok".as_slice()).unwrap();
        files.write_bytes_at("/binary", vec![255]).unwrap();
        let mut explorer = UiFileExplorer::new("/");
        explorer.open(&files, "/good").unwrap();
        assert!(explorer.open(&files, "/binary").is_err());
        assert_eq!(explorer.text, "ok");
        explorer.preview_limit = 1;
        assert!(explorer.open(&files, "/good").is_err());
        assert!(explorer.error.is_some());
    }
}
