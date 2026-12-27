//! What the tools of the engine share (the debug menu, the editor of the designs of the ui).
use super::*;
use std::path::Path;

/// A row for buttons side by side, as high as a button with its margin. A button takes all the room left: give it a size.
pub(crate) fn button_row(ui: &mut Draw) -> UiScope<'_, Draw> {
    let style = ui.ui_style();
    let button = UiButton::new(UiText::new("A")).ui_size(ui);
    let height = ui.ui_world(&button.y) + ui.ui_world(&style.margin.y) * style.margin_coef * 2.;
    ui.ui_set_margin_coef(0.);
    ui.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value(height)), UiSeparatorAxis::X)
}

/// The room left before the buttons of [`path_buttons`], in a [`button_row`].
pub(crate) fn before_path_buttons(row: &mut Draw) -> UiVec {
    let rect = row.ui_remaining();
    let style = row.ui_style();
    let margin = row.ui_world(&style.margin.x) * style.margin_coef;
    // Two squares, and the margins of the three elements.
    let side = path_button_side(row);
    UiVec::new(UiFloat::value((rect.size.x - side * 2. - margin * 6.).max(0.0001)), UiFloat::ZERO)
}
fn path_button_side(row: &mut Draw) -> float {
    let button = row.ui_style().button.size.y;
    row.ui_world(&button)
}

/// Opens the folder in the file explorer. When it doesn't exist yet (nothing was exported), the closest one around it. Gives the
/// message to show when it can't.
pub(crate) fn open_folder(folder: &Path) -> Option<String> {
    let there = folder.ancestors().find(|folder| !folder.as_os_str().is_empty() && Fs.exist_at(folder)).unwrap_or(Path::new("."));
    Native.open(there).err().map(|error| format!("Can't open {}: {error}", there.display()))
}

/// Two small square buttons at the end of a [`button_row`]: to open the folder where `path` is (or itself if it is one), and to
/// copy it. Gives the message to show, if any.
pub(crate) fn path_buttons(row: &mut Draw, path: &Path) -> Option<String> {
    let side = path_button_side(row);
    let mut button = |icon: UiIcon, tooltip: &str| {
        row.ui_set_next_size(UiVec::new(UiFloat::value(side), UiFloat::ZERO));
        let output = row.ui_id(tooltip).ui_add(UiButton::new(icon));
        row.ui_tooltip(output.id, tooltip);
        output.is_clicked()
    };
    let open = button(UiIcon::FOLDER, "Open the folder");
    let copy = button(UiIcon::COPY, "Copy the path");
    if open {
        if path.is_dir() || !Fs.exist_at(path) {
            return open_folder(path);
        }
        return Native.reveal(path).err().map(|error| format!("Can't open the folder of {}: {error}", path.display()));
    }
    if copy {
        // Whole: it is pasted in another app.
        let whole = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        row.ui_set_clipboard(whole.display().to_string());
        return Some(format!("Copied: {}", whole.display()));
    }
    None
}

/// `path`, with its [`path_buttons`].
pub(crate) fn path_row(ui: &mut Draw, path: &Path) -> Option<String> {
    let mut row = button_row(ui);
    let size = before_path_buttons(&mut row);
    row.ui_set_next_size(size);
    row.ui_add(UiText::caption(ui_format!("{}", path.display())));
    path_buttons(&mut row, path)
}
