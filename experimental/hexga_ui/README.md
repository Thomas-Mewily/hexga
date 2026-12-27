🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Ui

An immediate mode user interface for any `Drawer` of `hexga_draw`, without any rendering api.

- **Units that depend on the screen**: a `UiFloat` is made of pixels, of units of the world, and of parts of the monitor, the window
  and the viewport. Ex: a text as big on every screen whatever the size of the window, a margin of 8 pixels, a panel of a third of the
  window. `UiVec` and `UiRect` are the same in two dimensions. They are converted with a `UiResolution` (`GetUiResolution`).
- **`UiDrawer`**: a drawer that lays out the ui (ex: `Draw` in `hexga_engine`). The elements of a container follow each other
  along its axis (`UiSeparatorAxis`), or fill the cells of a grid. What is asked for the next element only: its place
  (`ui_set_next`), its size, its margin (`ui_margin`), its alignment, its id (`ui_id("settings")`). Each element is clipped to
  its space with the scissor.
- **The input comes from the events**: the drawer is an `EventHandler<AppEventAction>` (`hexga_app_event`). It consumes the mouse
  and the touches over the ui drawn last: a click on a button isn't for the game behind it. One element is hot (under the
  cursor), one is active (held down).
- **Touch screens**: a tap clicks, a long touch opens a context menu. A finger that moves scrolls what is under it, that goes on for
  a moment once it is released, and doesn't click. It drags what can be dragged along its way (a slider, a handle, a carousel, the
  title of a window). In something that scrolls, what is moved to another place (`ui_drag`) is held for a moment first. Two fingers
  zoom and rotate `ui_viewport`. A finger that begins over the ui stays for the ui, the others are for the game. An element of
  yours says what it does with the fingers in its `UiSense` (`pan`, `drag`, `zoom`), and reads `ui_gesture`. A text focused with a
  finger shows the keyboard of the phone (Android, web), unless the ui draws a `UiVirtualKeyboard`.
- **The back end and the front end are apart**: the elements only hold what to show (a text, if a box is checked...). How they
  look is the `UiStyle` (data: the colors, the sizes of the texts, the margins, the speed of the animations...) and the
  theme (data too: its shape, flat, round or outlined, and the images of its nine slices; drawn by the code of `UiTheme`). Both
  are serializable, kept in the `UiState`, and can be changed or scoped at any moment (`ui_style_mut`, `ui_set_theme`,
  `ui_scope_theme`).
  The margin of an element is `style.margin * margin_coef + the margin asked for it`.
- **The memory**: since when an element is visible (to fade it in), the scrolls (`ui_scroll`, `ui_set_scroll`), the sizes of the
  areas and the places of the windows.
- **The texts** are formatted in a single string, cleared at each frame: `ui.ui_text(ui_format!("{score} points"))` doesn't
  allocate. `ui_format` writes a text by parts (with a `UiWriter`), and gives a `UiStrID` that any element takes.
  A `UiStrID` made from a `&'static str` or an `Arc<str>` isn't copied in this string, and never expires.
- **Elements** (`UiElement`): `UiText`, `UiImage`, `UiButton` (with any content: a text, an image...), `UiCheckbox`, `UiRadio`,
  `UiProgressBar`, `UiSeparator`, `UiList`, `UiScrollList` (only the visible elements are made: a million is fine), `UiArea`
  (resizable), `UiWindow` (a popup that can be moved, resized, minimized, maximized and closed). `UiAreaPressable` and `UiAreaToggle` are the invisible parts
  that read the input. `ui_enable(false, element)` keeps the space of an element without drawing it. Each one gives a `UiOutput`.
  Few types, with long parameters: a password is a `UiTextInput`, a list can be dragged to swap its elements or shown by pages, a
  progress is a bar, a ring, a pie or a cooldown.
  - Concepts: the code says what to draw, a **look** says how. `UiChoice` (`ui_choice`: pick one or several values: radios, tabs,
    chips, a combo box...), `UiSections` (`ui_sections`: contents with a name: collapsing headers, tabs, a list on the left, a
    carousel...), `UiCheckbox` (a box, a switch, a button, an icon...), `UiNumber` (`ui_number`: a field, a slider, a knob,
    stars), `UiActions` (`ui_actions`: buttons, a list, a menu bar, a `...` button, a radial menu), `UiFloating`
    (`ui_floating`: a window, a popup, a side panel...), `UiCollection` (a table, rows, cards). The look is the one of the element
    (`ui_set_look`, or a file: see `examples/data_driven`), else of the code (`with_look`), else of the style (`UiStyle::look`).
  - Inputs: `UiTextInput` (a line, a password, a search, several lines, some code), `UiNumberInput` (dragged or typed, a spin
    box), `UiSlider` (one or two thumbs, by steps, vertical), `UiComboBox`, `UiColorButton` and `UiColorPicker`, `UiDatePicker`
    and `UiCalendar`, `UiKeyBinding`, `ui_rating`, `UiVirtualKeyboard`, `UiVirtualJoystick`.
  - Containers: `ui_scroll_area`, `UiCollapsing` (a tree, `ui_accordion`), `ui_splitter`, `ui_group_box`, `ui_flow` (wrap, stack,
    masonry), `ui_aspect_ratio`, `ui_bar` (a toolbar, a status bar), `ui_side_panel`, `ui_property` (a property grid),
    `ui_carousel`, `ui_breadcrumb`, `ui_stepper`, `UiDock` (`ui_dock`: tabs in splits that are resized, moved by their title,
    and detached in windows, like in an IDE).
  - Over the rest: `ui_menu_bar`, `ui_context_menu` (`UiMenuItem`s), `UiPopup` (a popover with an arrow), `ui_tooltip`,
    `ui_toast`, `ui_dim` (before a modal window), drag and drop (`ui_drag`, `ui_drop`).
  - Display: `UiPlot` (a line, bars, a sparkline), `UiRepartition` (a pie, a donut, a bar of parts), `UiTable` (sorted,
    resized columns), `ui_badge`, `UiInputIcon` (a key, a button of the mouse or of a gamepad, a prompt for the device used
    last), `UiTutoGamepad`, `UiTutoKeyboard` (QWERTY, AZERTY or QWERTZ, with or without the numeric keypad) and `UiTutoMouse` (what each button does), and their parts (`UiTutoButton`, `UiTutoDpad`, `UiTutoStick`,
    `UiTutoLabel`), `UiBatterie`.
  - Games and tools: `UiRadialMenu`, `UiDialogueBox`, `ui_floating_text`, `UiInspect` (an inspector made from the types),
    `UiConsole`, `ui_viewport` (a camera), `UiCurveEditor`, `UiGradientEditor`, `UiNodeGraph`, `UiTimeline`, `UiFileDialog`
    (on any `UiFileSystem`: the disk, files in memory).
- **Navigation**: `Tab` (and `Shift + Tab`) goes to the next element, the arrows, `WASD`, the d-pad and the stick of a gamepad
  move the focus around (or change a slider, a carousel...), `Enter`, `Space` or `South` click it. The keys are in
  `UiNavigation::directions`: `ui.with_ui(|ui| ui.memory.navigation.directions = DpadActions::arrows())`.
- **Search**: `Ctrl + F` searches in all the texts of the ui, as in a web browser, even the ones scrolled out: `Enter` and `F3` go to
  the next match, `Shift + Enter` to the previous one, `Escape` closes it. The app opens it with `ui.ui_set_find(Some(""))`, and an
  app with its own search turns it off with `UiNavigation::find`. A closed part or another tab isn't drawn, so it isn't searched.

```ignore
let ui = &mut Draw;
let mut panel = ui.ui_panel(UiVec::new(UiFloat::monitor_min(0.3), UiFloat::ZERO), UiSeparatorAxis::Y);
panel.ui_title("Settings");
if panel.ui_button("Play").is_clicked() {
    play();
}
panel.ui_checkbox(&mut sound, "Sound");
panel.ui_add(UiProgressBar::new(0.7));
```

To find an element, run the dictionary of all of them, with a demo and its code for each one (by name, by kind, or at random):
`cargo run -p hexga_ui --example components`.

See the examples: `widgets`, `scroll` (a million elements), `scroll_event_handler` (the same, the app being a struct) and `glass_theme` (a theme of frosted glass):
`cargo run -p hexga_ui --example widgets`. Each group of elements has its own small example:
- concepts and their looks: `looks`;
- inputs: `text_input`, `numbers`, `pickers`, `toggles`;
- containers: `tabs`, `collapsing`, `accordion`, `navigation`, `carousel`, `lists`, `layouts`, `masonry`, `bars`;
- over the rest: `menus`, `popups`, `drag_and_drop`;
- display: `plots`, `repartitions`, `progress`, `progress_shapes`, `table`, `input_icons`, `input_devices`, `input_tuto`, `input_keyboard`;
- tools: `inspector`, `viewport`, `node_graph`, `curve_editor`, `timeline`;
- games: `game_hud`, `dialogue`, `radial_menu`.

`file_explorer` is a simple file explorer, and `ide` the layout of an IDE (a dock: a file explorer, two codes side by side, a
terminal under them), both made from many of them.

```rust
use hexga_ui::prelude::*;
use hexga_math::prelude::*;

// 10% of the height of a 1920x1080 monitor, minus 8 pixels.
let height = UiFloat::monitor_min(0.1) - UiFloat::pixel(8.);
let scale = UiResolution { monitor: vec2(1920., 1080.), window: vec2(800., 600.), viewport: vec2(400., 600.), pixel_per_unit: vec2(50., 50.) };
assert_eq!(height.to_pixel_in(&scale), 100);
```

### Native windows

`UiWindow::with_mode(UiWindowMode::Native)` opens a separate desktop window when
using `hexga_engine::Draw`. Its content is drawn through the returned UI scope;
closing the OS window updates `open`. Switching back to `UiWindowMode::Ui` embeds
the content again. Use a stable `ui_id` when the surrounding layout changes.
The platform window is created after the frame, so its content becomes available
on the following frame. Web keeps the embedded fallback.

Run `cargo run -p hexga_ui --example window_mode` to switch modes, or add
`-- --native` to start detached.

Switching modes preserves the client rectangle (position and size). Native windows
use equal pixel scales on both axes, so resizing does not stretch text. Position
transfer depends on platform support; Wayland compositors generally control window
placement and do not expose global window coordinates.

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.

## Ranges and defaults

Slider helpers take a range: `ui.ui_slider(&mut value, 0.0..=1.0)`.
Owned ranges and shared references have fixed bounds. A mutable reference adds editable min/max fields:

```rust,ignore
let mut bounds = UiRange::new(0.0..=100.0).with_ui(20.0..=80.0);
ui.ui_slider(&mut value, &mut bounds);
ui.ui_range_slider(&mut low, &mut high, &bounds);
ui.ui_slider_default(&mut volume, 0.0..=1.0, 0.7);
```

Hard limits always contain the editable UI bounds. Mutable standard ranges (`&mut (0.0..=1.0)`) edit their own endpoints;
use `UiRange` when those edits need fixed hard limits. Floating-point `a..b` also uses both endpoints as slider limits.
Overlapping range thumbs wait for movement: left/down selects the minimum, right/up selects the maximum.
`ui_resettable` adds a small reset arrow to an arbitrary editor, with a caller-provided default.
The `numbers` example demonstrates all three reference forms and resetting.

## Filesystem explorer

`UiFileExplorer::show` accepts any `FileSystemRead` backend for browsing and a bounded UTF-8 preview.
`show_writable` adds an editor, Save, New file and Create folder using `FileSystemWrite`. Errors are shown in the component;
unsaved text is preserved until saved or explicitly discarded. Paths are passed to the supplied filesystem exactly.
The `fs_explorer` example uses `FsMemory` on desktop and web. `UiFs(&files)` also adapts these backends to `UiFileDialog`.

## Reusable themes and named layouts

`UiLayoutTheme` stores one reusable style and theme. `UiLayoutFiles` references
several theme files and maps widget names to `UiWidgetLayout` rules: theme index,
text, icon asset, size, alignment, split axis, and local style overrides.
`UiLengthEdit` supports replacing a length, multiplying it, and adding or
subtracting units.

With `hexga_engine` and its `serde` feature, `UiDesign.load` installs a catalog.
Code uses `ui_named_button("game_over").is_clicked()` and named panels/text;
the files control presentation. F7 → Interface design → UI design edits the
same document live, with Save, Reload, Undo, Export and backups. It is a dock:
several files can be open, new ones created or randomized, and one of them used
by the app, or as soon as it starts (`UiDesign.apply` and `UiDesign.set_default`).

`UiDynTheme` is the code-backed alternative: a borrowed static `&dyn UiTheme<D>`
or shared `Rc<dyn UiTheme<D>>`, scoped with `ui_scope_dynamic_theme`. It has serde
implementations that explicitly fail in both directions. The ordinary data
model remains serializable.

See [the data-driven examples](examples/data_driven/README.md). Run:

```sh
cargo run -p hexga_ui --example ui_design
cargo run -p hexga_ui --example dynamic_theme
```

Examples are grouped into `basic`, `layout`, `text`, `navigation`, `windows`,
`tools`, `events`, `game`, and `data_driven`.
