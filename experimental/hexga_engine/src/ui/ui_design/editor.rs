//! The editor of the designs of the ui: a dock with the files, then each design open.
use super::*;
use crate::ui::tools::{button_row, path_row};
use hexga::random::Rng;

/// The files of the designs are listed again after this long.
const FILES_REFRESH: Duration = Duration::from_secs(1.);

/// A tab of the editor: a design open, or the list of the files (`None`).
#[derive(Clone, Debug)]
struct DesignTab {
    id: Option<u64>,
    title: String,
}
impl DesignTab {
    const FILES: Self = Self { id: None, title: String::new() };
    const fn new(id: u64) -> Self {
        Self { id: Some(id), title: String::new() }
    }
}
/// Its title changes, it stays the same tab.
impl PartialEq for DesignTab {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl std::hash::Hash for DesignTab {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
impl std::fmt::Display for DesignTab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.title)
    }
}

/// What is asked while the tabs are drawn, done after them.
enum DesignAction {
    New,
    Random,
    Browse,
    Open(PathBuf),
    /// Used by the app. `None`: the one of the app.
    Apply(Option<u64>),
    /// Used when the app starts.
    Default(u64, bool),
    Export(u64),
    Close(u64),
}

/// What is shown of a design.
pub(super) struct DesignView {
    /// As a text, in RON or JSON, instead of its fields.
    text: bool,
    editor: UiSerdeEditor,
    theme: usize,
    widget: usize,
    theme_open: bool,
    looks_open: bool,
    widget_open: bool,
}
impl Default for DesignView {
    fn default() -> Self {
        Self { text: false, editor: UiSerdeEditor::new().with_lines(14), theme: 0, widget: 0, theme_open: true, looks_open: false, widget_open: true }
    }
}

/// The state of the editor.
#[derive(Default)]
pub(super) struct DesignEditor {
    dock: UiDock<DesignTab>,
    /// The design of the app that got its tab.
    app_shown: Vec<u64>,
    opening: DialogAnswer<PathBuf>,
    exporting: Option<(u64, DialogAnswer<SaveTarget>)>,
    /// The files of [`PathConfig::ui_design_dir`].
    files: Vec<PathBuf>,
    files_read: Option<Time>,
    status: String,
}

impl DesignEditor {
    /// Shows the tab of this design, added after the last ones.
    fn open_tab(&mut self, id: u64) {
        let tab = DesignTab::new(id);
        if !self.dock.focus(&tab) {
            let next_to = (0..id).rev().map(DesignTab::new).find(|tab| self.dock.contains(tab)).unwrap_or(DesignTab::FILES);
            self.dock.insert_after(tab, &next_to);
        }
    }
    fn read_files(&mut self) {
        let now = Time::since_launch();
        if self.files_read.is_some_and(|read| now - read <= FILES_REFRESH) {
            return;
        }
        self.files_read = Some(now);
        // The directory doesn't exist before the first design is saved.
        self.files = Fs.read_dir_at(Path::ui_design_dir()).map(|files| files.filter_map(Result::ok).collect()).unwrap_or_default();
        self.files.retain(|path| path.extension().is_some_and(|extension| extension == "ron" || extension == "json"));
        self.files.sort();
    }
}

impl Designs {
    pub(super) fn show(&mut self, ui: &mut Draw) {
        self.answers();
        // The space left that is seen (in a scroll area, there is more), but always enough to edit.
        let least = ui.ui_world(&UiFloat::monitor_min(0.4));
        let seen = ui.ui_current().clip.size.y as float / ui.ui_resolution().pixel_per_unit.y.abs().max(1e-6);
        let height = ui.ui_remaining().size.y.min(seen).max(least);
        ui.ui_set_margin_coef(0.);
        let mut dock = std::mem::take(&mut self.editor.dock);
        if !dock.contains(&DesignTab::FILES) {
            dock.insert_after(DesignTab::FILES, &DesignTab::FILES);
        }
        self.editor.dock = dock;
        if self.app != self.editor.app_shown {
            self.editor.app_shown = self.app.clone();
            for app in &self.app {
                self.editor.open_tab(*app);
            }
        }
        let mut dock = std::mem::take(&mut self.editor.dock);
        dock.for_each_mut(|tab| {
            tab.title = match self.get(tab.id) {
                Some(session) if session.dirty => format!("{} *", session.name()),
                Some(session) => session.name(),
                None => "Files".to_owned(),
            }
        });
        let mut action = None;
        dock.show(ui, UiVec::new(UiFloat::ZERO, UiFloat::value(height)), |ui, tab| {
            let asked = match tab.id {
                Some(id) => self.design(ui, id),
                None => self.files(ui),
            };
            action = asked.or(action.take());
        });
        self.editor.dock = dock;
        if let Some(action) = action
            && let Err(error) = self.act(action)
        {
            self.editor.status = error;
        }
    }

    /// The dialogs of the platform that answered.
    fn answers(&mut self) {
        if let Some(path) = self.editor.opening.take() {
            self.editor.status = match self.act(DesignAction::Open(path)) {
                Ok(()) => String::new(),
                Err(error) => error,
            };
        }
        if let Some((id, answer)) = &mut self.editor.exporting
            && let Some(target) = answer.take_answer()
        {
            let id = Some(*id);
            self.editor.exporting = None;
            if let (Some(target), Some(session)) = (target, self.get_mut(id)) {
                let written = session.export(target.path()).and_then(|bytes| target.write(bytes).map_err(|error| error.to_string()));
                session.status = match written {
                    Ok(()) => format!("Exported to {}", target.path().display()),
                    Err(error) => format!("Can't export: {error}"),
                };
            }
        }
    }

    fn act(&mut self, action: DesignAction) -> Result<(), String> {
        match action {
            DesignAction::New => {
                let id = self.create("theme", UiLayoutTheme::default());
                self.editor.open_tab(id);
            }
            DesignAction::Random => {
                let id = self.create("random", UiLayoutTheme::random(&mut Rng));
                self.editor.open_tab(id);
            }
            DesignAction::Browse => {
                let dialog = FileDialog::new().with_title("Open a design of the ui").with_filter("Design of the ui", ["ron", "json"]);
                self.editor.opening = Native.open_file(dialog);
            }
            DesignAction::Open(path) => {
                let id = self.open(&path)?;
                self.editor.open_tab(id);
            }
            DesignAction::Apply(id) => self.applied = id.filter(|id| self.app.last() != Some(id)),
            DesignAction::Default(id, default) => {
                if !default {
                    return self.set_default(None);
                }
                let Some(session) = self.get_mut(Some(id)) else { return Ok(()) };
                if !Fs.exist_at(&session.path) {
                    session.save()?;
                }
                let path = session.path.clone();
                self.set_default(Some(&path))?;
                self.applied = Some(id);
            }
            DesignAction::Export(id) => {
                let Some(session) = self.get_mut(Some(id)) else { return Ok(()) };
                let name = format!("{}.ron", session.name());
                if cfg!(any(not(feature = "native_dialog"), target_os = "android")) {
                    // No dialog to choose where.
                    let target = Native.download(&name).map_err(|error| error.to_string())?;
                    target.write(session.export(target.path())?).map_err(|error| error.to_string())?;
                    session.status = format!("Exported to {}", target.path().display());
                } else {
                    let dialog = FileDialog::new().with_title("Export the design of the ui").with_file_name(name);
                    self.editor.exporting = Some((id, Native.save_file(dialog.with_filter("RON", ["ron"]).with_filter("JSON", ["json"]))));
                }
            }
            DesignAction::Close(id) => {
                let backup = self.close(id)?;
                self.editor.dock.remove(&DesignTab::new(id));
                self.editor.dock.focus(&DesignTab::FILES);
                self.editor.status = match backup {
                    Some(backup) => format!("Closed. Its edits not saved are in {}", backup.display()),
                    None => String::new(),
                };
            }
        }
        Ok(())
    }

    /// The tab of the files: the ones open, then the ones of [`PathConfig::ui_design_dir`].
    fn files(&mut self, ui: &mut Draw) -> Option<DesignAction> {
        const ACTIONS: &[UiMenuItem] = &[UiMenuItem::new("New"), UiMenuItem::new("Random"), UiMenuItem::new("Open...")];
        let mut action = None;
        let mut ui = ui.ui_scroll_area(UiVec::ZERO);
        match ui.ui_add(UiActions::new(ACTIONS).with_look(UiActionsLook::Buttons)).value.map(|item| item.label) {
            Some("New") => action = Some(DesignAction::New),
            Some("Random") => action = Some(DesignAction::Random),
            Some(_) => action = Some(DesignAction::Browse),
            None => {}
        }
        if !self.editor.status.is_empty() {
            ui.ui_add(UiText::caption(self.editor.status.as_str()));
        }
        self.editor.read_files();
        let mut files: Vec<PathBuf> = self.open.iter().map(|session| session.path.clone()).collect();
        files.extend(self.editor.files.iter().filter(|path| self.find(path).is_none()).cloned());
        if files.is_empty() {
            ui.ui_add(UiText::caption("No design yet: create one, or open a file"));
        } else {
            let height = ui.ui_style().list.item * (files.len() + 1) as float + UiFloat::monitor_min(0.002);
            let table = UiTable::new(&["Design", "State"], files.len()).with_widths(&[1., 1.2]).with_size(UiVec::new(UiFloat::ZERO, height));
            let clicked = table.show(&mut *ui, |ui, row, column| {
                let path = &files[row];
                if column == 0 {
                    ui.ui_text(ui_format!("{}", path.file_name().unwrap_or_default().display()));
                    return;
                }
                let id = self.find(path);
                let states = [
                    (id.is_some() && id == self.styled(), "in use"),
                    (self.is_default(path), "default"),
                    (id.is_some_and(|id| self.app.iter().any(|app| *app == id)), "of the app"),
                    (self.get(id).is_some_and(|session| session.dirty), "not saved"),
                ];
                let states: Vec<&str> = states.into_iter().filter(|(is, _)| *is).map(|(_, name)| name).collect();
                ui.ui_text(states.join(", "));
            });
            if let Some(row) = clicked.value.clicked.or(clicked.value.opened) {
                action = Some(DesignAction::Open(files.swap_remove(row)));
            }
        }
        if self.applied.is_some() && ui.ui_button("Style of the app").is_clicked() {
            action = Some(DesignAction::Apply(None));
        }
        if let Some(message) = path_row(&mut ui, Path::ui_design_dir()) {
            self.editor.status = message;
        }
        action
    }

    /// The tab of a design.
    fn design(&mut self, ui: &mut Draw, id: u64) -> Option<DesignAction> {
        let (used, default) = (self.styled() == Some(id), self.get(Some(id)).is_some_and(|session| self.is_default(&session.path)));
        let session = self.get_mut(Some(id))?;
        let mut action = None;
        {
            let mut row = button_row(ui);
            let mut used = used;
            if row.ui_checkbox(&mut used, "In use").value {
                action = Some(DesignAction::Apply(used.then_some(id)));
            }
            let mut default = default;
            let output = row.ui_checkbox(&mut default, "Default");
            row.ui_tooltip(output.id, "Used when the app starts");
            if output.value {
                action = Some(DesignAction::Default(id, default));
            }
        }
        let file = [
            UiMenuItem::new("Export..."),
            UiMenuItem::new("Reload").with_enabled(!session.originals.is_empty()),
            UiMenuItem::new("Open the backups"),
            UiMenuItem::SEPARATOR,
            UiMenuItem::new("Close"),
        ];
        let items = [
            UiMenuItem::new("File").with_children(&file),
            UiMenuItem::new("Save").with_enabled(session.dirty),
            UiMenuItem::new("Undo").with_enabled(!session.undo.is_empty()),
            UiMenuItem::new("Random"),
        ];
        let result = match ui.ui_add(UiActions::new(&items).with_look(UiActionsLook::Bar)).value.map(|item| item.label) {
            Some("Save") => session.save(),
            Some("Undo") => session.undo(),
            Some("Reload") => session.reload(),
            Some("Random") => {
                let mut draft = (*session.document).clone();
                let theme = &mut draft.themes[Ord::min(session.view.theme, session.document.themes.len() - 1)];
                *theme = UiLayoutTheme { name: std::mem::take(&mut theme.name), ..UiLayoutTheme::random(&mut Rng) };
                session.accept(draft)
            }
            Some("Export...") => {
                action = Some(DesignAction::Export(id));
                Ok(())
            }
            Some("Open the backups") => Native.open(session.backup_dir()).map_err(|error| error.to_string()),
            Some("Close") => {
                action = Some(DesignAction::Close(id));
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(error) = result {
            session.status = error;
        }
        if let Some(message) = path_row(ui, &short_path(&session.path)) {
            session.status = message;
        }
        ui.ui_add(UiText::caption(session.status.as_str()));
        ui.ui_radios(&mut session.view.text, &[(false, "Fields"), (true, "RON / JSON")], UiChoiceLook::Tab);
        // Preview edits on a clone: a bad reference never replaces the live design.
        let mut draft = (*session.document).clone();
        let mut ui = ui.ui_id(session.view.text).ui_scroll_area(UiVec::ZERO);
        if !session.view.text {
            session.fields(&mut ui, &mut draft);
        } else if session.file == DesignFile::Theme {
            session.view.editor.show(&mut *ui, &mut draft.themes[0]);
        } else {
            session.view.editor.show(&mut *ui, &mut draft);
        }
        if draft != *session.document
            && let Err(error) = session.accept(draft)
        {
            session.status = error;
        }
        action
    }
}

impl DesignSession {
    /// The fields edited most often.
    fn fields(&mut self, ui: &mut Draw, draft: &mut UiDesignDocument) {
        let view = &mut self.view;
        let names: Vec<_> = draft.themes.iter().map(|theme| theme.name.clone()).collect();
        view.theme = Ord::min(view.theme, names.len() - 1);
        if names.len() > 1 {
            ui.ui_property("Theme").ui_combo_box(&mut draft.catalog.default_theme, &names);
            ui.ui_property("Edited").ui_combo_box(&mut view.theme, &names);
        }
        let theme = &mut draft.themes[view.theme];
        ui.ui_property("Name").ui_text_input(&mut theme.name);
        if let Some(mut quick) = ui.ui_collapsing("Colors and shape", &mut view.theme_open) {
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
            let UiPalette { background, surface, hot, active, accent, text, text_dim, border, on_accent, danger, warning, success, info } = &mut theme.style.color;
            let colors = [
                ("Background", background),
                ("Surface", surface),
                ("Hovered", hot),
                ("Pressed", active),
                ("Accent", accent),
                ("On accent", on_accent),
                ("Text", text),
                ("Dim text", text_dim),
                ("Border", border),
                ("Danger", danger),
                ("Warning", warning),
                ("Success", success),
                ("Info", info),
            ];
            for (name, color) in colors {
                quick.ui_property(name).ui_color(color);
            }
            let mut row = button_row(&mut quick);
            let half = UiVec::new(UiFloat::value(row.ui_remaining().size.x / 2.) - row.ui_style().margin.x * 2., UiFloat::ZERO);
            for (label, coef) in [("All sizes -10%", 0.9), ("All sizes +10%", 1.1)] {
                row.ui_set_next_size(half);
                if row.ui_button(label).is_clicked() {
                    theme.style = theme.style.scaled(coef);
                }
            }
        }
        if let Some(mut quick) = ui.ui_collapsing("Looks: tabs, combo box, slider...", &mut view.looks_open) {
            let looks = &mut theme.style.look;
            look_choice(&mut quick, "Toggle", &mut looks.toggle);
            look_choice(&mut quick, "Choice", &mut looks.choice);
            look_choice(&mut quick, "Sections", &mut looks.sections);
            look_choice(&mut quick, "Number", &mut looks.number);
            look_choice(&mut quick, "Actions", &mut looks.actions);
            look_choice(&mut quick, "Floating", &mut looks.floating);
            look_choice(&mut quick, "Collection", &mut looks.collection);
        }
        // The named widgets are in the catalog.
        if self.file == DesignFile::Theme {
            return;
        }
        let widgets: Vec<_> = draft.catalog.widgets.keys().chain(&self.seen).cloned().collect::<BTreeSet<_>>().into_iter().collect();
        if widgets.is_empty() {
            return;
        }
        view.widget = Ord::min(view.widget, widgets.len() - 1);
        ui.ui_property("Named widget").ui_combo_box(&mut view.widget, &widgets);
        let name = &widgets[view.widget];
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
        if let Some(mut quick) = ui.ui_collapsing("Widget content and layout", &mut view.widget_open) {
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
            quick.ui_property("Button +/- pixels").ui_number(&mut widget.style.button_height.add.pixel, -32.0..=64.0);
            quick.ui_radios(&mut widget.axis, &[(UiSeparatorAxis::X, "Row"), (UiSeparatorAxis::Y, "Column"), (UiSeparatorAxis::Min, "Min axis")], UiChoiceLook::Button);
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
