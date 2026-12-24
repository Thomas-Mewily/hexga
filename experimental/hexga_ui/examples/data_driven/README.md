# Data-driven UI

Run `cargo run -p hexga_ui --example ui_design` for the live designer, or
`cargo run -p hexga_ui --example dynamic_theme` for runtime painters.
The existing `styles`, `style_editor`, `nine_slice`, and `glass_theme` examples
also live here; their Cargo names have not changed.

## Files and responsibilities

- `design/garden.ron` and `design/arcade.ron` each contain one
  `UiLayoutTheme<UiDrawTheme>`: a name, `UiStyle` (colors, text, dimensions,
  margins, windows, animations), and `UiDrawTheme` (shape and nine-slice images).
  Reuse these files across projects by referencing them from another catalog.
- `design/layouts.ron` is a `UiLayoutFiles` catalog. `themes` lists single-theme
  paths, `default_theme` chooses the initial index, and `widgets` maps semantic
  names to presentation rules. Theme paths are relative to the catalog and can
  use `../shared/...` or absolute paths.
- `text` and `icon` describe a named button's content. Icon paths are relative
  to the catalog. Texture paths inside theme slices use the normal engine asset
  resolver. Missing icons leave the text visible and report an editor error.
- Game state, actions, list contents, and scores stay in Rust. Files are data,
  not scripts; no behavior is executed from a theme file.

```rust,ignore
UiDesign.load("my_project/ui/layouts.ron")?;
// Each frame:
Draw.ui_design(|ui| {
    ui.ui_named_panel("menu", |ui| {
        if ui.ui_named_button("game_over").is_clicked() {
            restart_game();
        }
        ui.ui_named_text_value("score_row", ui_format!("{player}: {score}"));
    });
});
```

A named layout selects a theme with `theme: Some(0)`, or inherits its parent
with `None`. Optional `size` and `align` determine placement; a centered panel
uses the remaining space. `axis` can be `x`, `y`, `min`, `max`, `current`, or
`opposite`. Repeat a named row inside differently identified parent containers
for stable, distinct row IDs.

`style` applies local overrides after the selected/inherited theme. `scale`
multiplies all dimensions. The length edits for `button_height`, `text_size`,
`padding`, and `margin` apply **set → multiply → add**:

```ron
style: (
    scale: 1.0,
    button_height: (
        set: Some((viewport_min: 0.06)),
        multiply: 1.2,
        add: (pixel: -2.0),
    ),
)
```

Unspecified edits inherit. `UiFloat` combines pixels, world units, and
monitor/window/viewport proportions. The catalog is deliberately concise;
saving writes the complete model, including its defaults.

## Editing and recovery

Use the embedded editor, or **F7 → Interface design → UI design**. Quick controls
edit colors, shape/rounding, proportional sizes, labels, icon assets, theme
indices, and axes. The advanced tree + RON/JSON editor exposes all fields,
including nine slices and window styles. Add another named layout by editing the
catalog's `widgets` map there. To add a theme, add its model and matching file
path in the resolved document.

Valid edits preview immediately, with no recompilation. Before each accepted
edit, the previous resolved document is saved under `.tmp/ui-layouts` beside the
catalog. **Undo** keeps the last 32 accepted versions in memory. **Save** backs up
all previous files and writes the new versions using the engine's atomic file
writes (enabled by default). File backups include a `files.txt` mapping to the
original paths. Preview backups contain the complete `UiDesignDocument`;
they can also be loaded with `UiDesignDocument::from_ron` and previewed with
`UiDesign.edit(document)`.

**Reload** rereads the catalog and its theme files; it backs up an unsaved
preview first. Invalid edits and failed reloads leave the current preview
intact. Save refuses to overwrite a file changed by another editor. Individual
file replacements are atomic by default; a multi-file save attempts rollback
on failure and retains the complete backup. It is not a filesystem-wide
transaction.

**Folder** opens the catalog directory; **Backups** opens its recovery directory.
The paths and errors remain visible in the editor. On the web, files use the
engine's in-memory filesystem and a native folder explorer is unavailable;
folder-opening errors are reported. Copy files from the native example for
persistent artist authoring.

The debug menu uses its own stable style and disables custom painters while it
is drawn, so an unreadable application theme cannot hide its recovery controls.

## Runtime painters

`UiDynTheme<Draw>` accepts a borrowed `&'static dyn UiTheme<Draw>` or a shared
`Rc<dyn UiTheme<Draw>>`. The shared form can own application state without leaking
it. Use `ui_scope_dynamic_theme(Some(painter))` to restore the previous painter
on scope exit, or `ui_set_dynamic_theme` for a persistent override. `None`
returns to the data theme. Styles still supply dimensions and colors; overridden
trait methods control painting.

Both serde operations deliberately return errors for `UiDynTheme`: a file
cannot reconstruct code or references. Serializing `UiState` while a runtime
override is installed also returns an error. Serialize the data model instead,
and install the painter from Rust when the application starts.
