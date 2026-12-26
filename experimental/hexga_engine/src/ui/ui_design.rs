//! Named UI presentation, file persistence, and the live design editor.
use super::*;
use hexga::encoding::traits::{FromRon, ToRon};
use hexga::io::{FileSystemFreePath, FileSystemRead, FileSystemWrite, Fs};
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

struct DesignSession {
    path: PathBuf,
    document: Rc<UiDesignDocument>,
    originals: BTreeMap<PathBuf, Vec<u8>>,
    undo: Vec<Rc<UiDesignDocument>>,
    editor: UiSerdeEditor,
    status: String,
    dirty: bool,
    icons: BTreeMap<PathBuf, Option<Texture>>,
    /// The names drawn with this document: the editor lists them too, even if the file says nothing about them.
    seen: BTreeSet<String>,
    selected_theme: usize,
    selected_widget: usize,
    looks_open: bool,
    theme_open: bool,
    widget_open: bool,
    advanced_open: bool,
}
thread_local! {
    static DESIGN: RefCell<Option<DesignSession>> = const { RefCell::new(None) };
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

fn read_ron<T: serde::de::DeserializeOwned>(path: &Path) -> Result<(T, Vec<u8>), String> {
    let bytes = Fs.read_bytes_at(path).map_err(|error| format!("{}: {error}", path.display()))?.into_owned();
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let value = T::from_ron(text).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok((value, bytes))
}

impl DesignSession {
    fn load(path: PathBuf) -> Result<Self, String> {
        let path = design_path(Path::new(""), path);
        let (catalog, bytes) = read_ron::<UiLayoutFiles>(&path)?;
        catalog.validate()?;
        let mut originals = BTreeMap::from([(path.clone(), bytes)]);
        let mut themes = Vec::new();
        for file in &catalog.themes {
            let theme_path = design_path(path.parent().unwrap_or(Path::new(".")), file);
            if theme_path == path || originals.contains_key(&theme_path) {
                return Err("Theme files must be distinct from each other and the catalog".into());
            }
            let (theme, bytes) = read_ron(&theme_path)?;
            originals.insert(theme_path, bytes);
            themes.push(theme);
        }
        let document = UiDesignDocument { catalog, themes };
        document.validate()?;
        Ok(Self {
            path,
            document: Rc::new(document),
            originals,
            undo: Vec::new(),
            editor: UiSerdeEditor::new().with_tree_lines(7).with_lines(7),
            status: "Loaded. Edits preview immediately; Save writes files.".into(),
            dirty: false,
            icons: BTreeMap::new(),
            seen: BTreeSet::new(),
            looks_open: false,
            selected_theme: 0,
            selected_widget: 0,
            theme_open: true,
            widget_open: false,
            advanced_open: false,
        })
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
        for (file, theme) in self.document.catalog.themes.iter().zip(&self.document.themes) {
            let path = design_path(root, file);
            if path == self.path || writes.contains_key(&path) {
                return Err("Theme paths overlap the catalog or another theme".into());
            }
            writes.insert(path, theme.to_ron().map_err(|e| e.to_string())?.into_bytes());
        }
        writes.insert(self.path.clone(), self.document.catalog.to_ron().map_err(|e| e.to_string())?.into_bytes());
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

/// The current UI design. Call `load` once, then draw semantic names with
/// [`UiDesignExt`]. The debug menu's UI design panel edits this same document.
#[derive(Clone, Copy, Debug, Default)]
pub struct UiDesign;
impl UiDesign {
    /// A failed load leaves the current design untouched.
    pub fn load(self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = Fs.resolve_path(path).map_err(|e| e.to_string())?;
        let session = DesignSession::load(path)?;
        DESIGN.with_borrow_mut(|current| *current = Some(session));
        Ok(())
    }
    pub fn document(self) -> Option<Rc<UiDesignDocument>> {
        DESIGN.with_borrow(|session| session.as_ref().map(|s| s.document.clone()))
    }
    pub fn path(self) -> Option<PathBuf> {
        DESIGN.with_borrow(|session| session.as_ref().map(|s| s.path.clone()))
    }
    /// Validate, back up, and preview an edited document without saving over files.
    pub fn edit(self, document: UiDesignDocument) -> Result<(), String> {
        DESIGN.with_borrow_mut(|session| session.as_mut().ok_or("No UI design loaded")?.accept(document))
    }
    pub fn save(self) -> Result<(), String> {
        DESIGN.with_borrow_mut(|session| session.as_mut().ok_or("No UI design loaded")?.save())
    }
    /// An editor can also be embedded in the application, not only in the debug menu.
    pub fn editor(self, ui: &mut Draw) {
        let Some(mut session) = DESIGN.with_borrow_mut(Option::take) else {
            ui.ui_text("No design loaded. Call UiDesign.load(catalog_path).");
            return;
        };
        ui.ui_text(ui_format!("Catalog: {}", session.path.display()));
        ui.ui_text(if session.dirty {
            "Unsaved preview changes"
        } else {
            "Files are saved"
        });
        {
            let height = ui.ui_style().button.size.y + ui.ui_style().margin.y * 2.;
            let mut row = ui.ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
            for (label, action) in [("Save", 0), ("Reload", 1), ("Undo", 2), ("Folder", 3), ("Backups", 4)] {
                row.ui_set_next_size(UiVec::new(UiFloat::viewport_min(0.075), UiFloat::ZERO));
                if row.ui_button(label).is_clicked() {
                    let result = match action {
                        0 => session.save(),
                        1 => (|| {
                            let mut loaded = DesignSession::load(session.path.clone())?;
                            if session.dirty {
                                session.backup_preview()?;
                            }
                            loaded.status = "Reloaded all theme files and named layouts".into();
                            session = loaded;
                            Ok(())
                        })(),
                        2 => (|| {
                            if let Some(previous) = session.undo.last().cloned() {
                                session.backup_preview()?;
                                session.undo.pop();
                                session.document = previous;
                                session.icons.clear();
                                session.dirty = true;
                                session.editor = UiSerdeEditor::new();
                                session.status = "Restored previous preview. Save to keep it.".into();
                            }
                            Ok(())
                        })(),
                        3 => Native.open(session.path.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string()),
                        _ => Native.open(session.backup_dir()).map_err(|e| e.to_string()),
                    };
                    if let Err(error) = result {
                        session.status = error;
                    }
                }
            }
        }
        ui.ui_text(&*session.status);
        ui.ui_separator();
        ui.ui_text("Themes: reusable colors, sizes, shapes, slices and windows.");
        ui.ui_text("Catalog / widgets: names, text, icons, alignment and overrides.");
        // Preview edits on a clone: a bad reference never replaces the live design.
        let mut draft = (*session.document).clone();
        let names: Vec<_> = draft.themes.iter().map(|theme| theme.name.clone()).collect();
        session.selected_theme = Ord::min(session.selected_theme, names.len() - 1);
        ui.ui_property("Theme").ui_combo_box(&mut session.selected_theme, &names);
        let theme = &mut draft.themes[session.selected_theme];
        if let Some(mut quick) = ui.ui_collapsing("Theme colors and shape", &mut session.theme_open) {
            quick.ui_property("Accent").ui_color(&mut theme.style.color.accent);
            quick.ui_property("Surface").ui_color(&mut theme.style.color.surface);
            quick.ui_property("Background").ui_color(&mut theme.style.color.background);
            quick.ui_property("Text").ui_color(&mut theme.style.color.text);
            let mut shape = match theme.theme.shape {
                UiThemeShape::Flat => 0,
                UiThemeShape::Round { .. } => 1,
                UiThemeShape::Outline => 2,
            };
            if quick.ui_property("Shape").ui_combo_box(&mut shape, &["Flat", "Round", "Outline"]).value {
                theme.theme.shape = match shape {
                    0 => UiThemeShape::Flat,
                    1 => UiThemeShape::Round { corner: 0.3 },
                    _ => UiThemeShape::Outline,
                };
            }
            if let UiThemeShape::Round { corner } = &mut theme.theme.shape {
                quick.ui_property("Rounding").ui_slider(corner, 0.0..=0.5);
            }
            if quick.ui_button("All sizes -10%").is_clicked() {
                theme.style = theme.style.scaled(0.9);
            }
            if quick.ui_button("All sizes +10%").is_clicked() {
                theme.style = theme.style.scaled(1.1);
            }
        }
        if let Some(mut quick) = ui.ui_collapsing("Theme looks: tabs, combo box, slider...", &mut session.looks_open) {
            let looks = &mut theme.style.look;
            look_choice(&mut quick, "Toggle", &mut looks.toggle);
            look_choice(&mut quick, "Choice", &mut looks.choice);
            look_choice(&mut quick, "Sections", &mut looks.sections);
            look_choice(&mut quick, "Number", &mut looks.number);
            look_choice(&mut quick, "Actions", &mut looks.actions);
            look_choice(&mut quick, "Floating", &mut looks.floating);
            look_choice(&mut quick, "Collection", &mut looks.collection);
        }
        let widgets: Vec<_> = draft.catalog.widgets.keys().chain(&session.seen).cloned().collect::<BTreeSet<_>>().into_iter().collect();
        if !widgets.is_empty() {
            session.selected_widget = Ord::min(session.selected_widget, widgets.len() - 1);
            ui.ui_property("Named widget").ui_combo_box(&mut session.selected_widget, &widgets);
            let name = &widgets[session.selected_widget];
            let mut widget = draft.catalog.widgets.get(name).cloned().unwrap_or_default();
            let concept = ui.with_ui(|ui| ui.memory.concepts.get(&UiID::hash_hint(name.as_str())).copied());
            // Known once it was drawn.
            if let Some(concept) = concept {
                let look = &mut widget.look;
                match concept {
                    UiConcept::Toggle => look_override(ui, &mut look.toggle),
                    UiConcept::Choice => look_override(ui, &mut look.choice),
                    UiConcept::Sections => look_override(ui, &mut look.sections),
                    UiConcept::Number => look_override(ui, &mut look.number),
                    UiConcept::Actions => look_override(ui, &mut look.actions),
                    UiConcept::Floating => look_override(ui, &mut look.floating),
                    UiConcept::Collection => look_override(ui, &mut look.collection),
                }
            }
            if let Some(mut quick) = ui.ui_collapsing("Widget content and layout", &mut session.widget_open) {
                let mut theme_options = vec!["Inherit parent".to_owned()];
                theme_options.extend(names.iter().enumerate().map(|(i, name)| format!("#{i}: {name}")));
                let mut index = widget.theme.map_or(0, |i| i + 1);
                if quick.ui_property("Theme").ui_combo_box(&mut index, &theme_options).value {
                    widget.theme = index.checked_sub(1);
                }
                let mut text = widget.text.clone().unwrap_or_default();
                quick.ui_property("Label").ui_text_input(&mut text);
                if text != widget.text.as_deref().unwrap_or_default() {
                    widget.text = Some(text);
                }
                let mut icon = widget.icon.clone().unwrap_or_default();
                quick.ui_property("Icon asset").ui_text_input(&mut icon);
                if icon != widget.icon.as_deref().unwrap_or_default() {
                    widget.icon = if icon.is_empty() { None } else { Some(icon) };
                }
                quick.ui_property("Size multiplier").ui_slider(&mut widget.style.scale, 0.25..=3.0);
                quick
                    .ui_property("Button +/- pixels")
                    .ui_number(&mut widget.style.button_height.add.pixel, -32.0..=64.0);
                quick.ui_radios(
                    &mut widget.axis,
                    &[(UiSeparatorAxis::X, "Row"), (UiSeparatorAxis::Y, "Column"), (UiSeparatorAxis::Min, "Min axis")],
                    UiChoiceLook::Button,
                );
                let mut centered = widget.align == Some(UiAlign::CENTER);
                if quick.ui_checkbox(&mut centered, "Center in available space").value {
                    widget.align = if centered { Some(UiAlign::CENTER) } else { None };
                }
            }
            // A name only seen in the code is added to the file once it is edited.
            if draft.catalog.widgets.get(name).is_some_and(|before| *before != widget) || (!draft.catalog.widgets.contains_key(name) && widget != UiWidgetLayout::default()) {
                draft.catalog.widgets.insert(name.clone(), widget);
            }
        }
        if let Some(mut advanced) = ui.ui_collapsing("Advanced: all fields / RON / JSON", &mut session.advanced_open) {
            session.editor.show(&mut *advanced, &mut draft);
        }
        if draft != *session.document {
            if let Err(error) = session.accept(draft) {
                session.status = error;
            }
        }
        DESIGN.with_borrow_mut(|current| *current = Some(session));
    }
}

/// The look of a concept, for the whole theme.
fn look_choice<L: UiLookKind>(ui: &mut Draw, concept: &str, look: &mut L) {
    let looks: Vec<_> = L::ALL.iter().map(|look| (*look, look.name())).collect();
    ui.ui_property(concept).ui_radios(look, &looks, UiChoiceLook::Combo);
}
/// The look of a named element.
fn look_override<L: UiLookKind>(ui: &mut Draw, look: &mut Option<L>) {
    let looks: Vec<_> = std::iter::once((None, "Like the code or the theme")).chain(L::ALL.iter().map(|look| (Some(*look), look.name()))).collect();
    ui.ui_property("Look").ui_radios(look, &looks, UiChoiceLook::Combo);
}

/// The presentation of `name` in the current document.
fn layout_of(name: &str) -> UiWidgetLayout {
    DESIGN.with_borrow_mut(|session| {
        let Some(session) = session.as_mut() else {
            return UiWidgetLayout::default();
        };
        if !session.seen.contains(name) {
            session.seen.insert(name.to_owned());
        }
        session.document.catalog.widgets.get(name).cloned().unwrap_or_default()
    })
}

/// Draws with the presentation of `name`: its style while it lives, the rest for the next element.
fn scope_layout<'a>(ui: &'a mut Draw, name: &str, layout: &UiWidgetLayout) -> UiStyleScope<'a, Draw> {
    let document = UiDesign.document();
    let (style, theme) = match document.as_ref().and_then(|d| layout.theme.map(|index| &d.themes[index])) {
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
    let layout = layout_of(name);
    let icon = layout.icon.as_ref().and_then(|file| {
        DESIGN.with_borrow_mut(|session| {
            let session = session.as_mut()?;
            let path = session.path.parent().unwrap_or(Path::new(".")).join(file);
            if !session.icons.contains_key(&path) {
                let icon = match Texture::load(&path) {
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
    f(&mut scope_layout(ui, name, &layout), &layout, icon);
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
        scope_layout(self, name, &layout_of(name))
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
        if let Some(document) = UiDesign.document() {
            let theme = &document.themes[document.catalog.default_theme];
            let mut scoped = self.ui_scope_style(theme.style.clone());
            let mut scoped = scoped.ui_scope_theme(theme.theme.clone());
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
