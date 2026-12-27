//! A small demo of each component. The code of a demo is shown next to it, read from this file: a demo `name` is the function
//! `name`, and what it draws over the rest is `name_over`.
use hexga_engine::prelude::*;

/// What a component is for: the groups of the dictionary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Text,
    Choice,
    Number,
    Picker,
    Action,
    List,
    Section,
    Layout,
    Overlay,
    Display,
    Input,
    Game,
    Tool,
}
impl Kind {
    pub const ALL: [(Self, &str); 13] = [
        (Self::Text, "Text"),
        (Self::Choice, "One of, some of"),
        (Self::Number, "Number"),
        (Self::Picker, "Picker"),
        (Self::Action, "Action"),
        (Self::List, "List"),
        (Self::Section, "Sections"),
        (Self::Layout, "Layout"),
        (Self::Overlay, "Over the rest"),
        (Self::Display, "Display"),
        (Self::Input, "Keys and devices"),
        (Self::Game, "Game"),
        (Self::Tool, "Tool"),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|(kind, _)| *kind == self).map_or("", |(_, name)| *name)
    }
}

/// A component of the dictionary.
pub struct Component {
    pub name: &'static str,
    pub kind: Kind,
    /// In a few words.
    pub about: &'static str,
    /// The example of `hexga_ui` that shows more of it.
    pub example: &'static str,
    pub demo: fn(&mut Draw, &mut State),
    /// The name of [`Self::demo`].
    demo_name: &'static str,
}
impl Component {
    /// The code of its demo.
    pub fn code(&self) -> String {
        // The end of the lines depends on git.
        let source = include_str!("demos.rs").replace("\r\n", "\n");
        let body = |name: &str| -> Option<String> {
            let (_, code) = source.split_once(&format!("\nfn {name}("))?;
            let (_, code) = code.split_once("{\n")?;
            let (code, _) = code.split_once("\n}\n")?;
            Some(code.lines().map(|line| line.strip_prefix("    ").unwrap_or(line)).collect::<Vec<_>>().join("\n"))
        };
        let mut code = body(self.demo_name).unwrap_or_default();
        if let Some(over) = body(&format!("{}_over", self.demo_name)) {
            code += "\n\n// After the rest of the ui: over it.\n";
            code += &over;
        }
        code
    }
    pub fn matches(&self, search: &str) -> bool {
        search.split_whitespace().all(|word| {
            let word = word.to_lowercase();
            [self.name, self.about, self.kind.name()].iter().any(|text| text.to_lowercase().find(&word).is_some())
        })
    }
}

macro_rules! components {
    ($($name:literal $kind:ident $demo:ident $example:literal $about:literal)*) => {
        &[$(Component { name: $name, kind: Kind::$kind, about: $about, example: $example, demo: $demo, demo_name: stringify!($demo) }),*]
    };
}

pub const COMPONENTS: &[Component] = components! {
    "UiText" Text text "widgets" "A text: a title, a body or a caption."
    "UiText::markdown" Text markdown "markdown" "A text with bold, lists, links, code... Gives the link clicked."
    "UiTextInput" Text text_input "text_input" "A text on one line, edited."
    "UiTextInput::password" Text password "text_input" "A text whose letters are hidden."
    "UiTextInput::search" Text search "text_input" "A text to find something, with a hint while it is empty."
    "UiTextInput::multiline" Text multiline "text_input" "A text on several lines, that scrolls."
    "UiTextInput::code" Text code "text_input" "Some code, with the number of its lines."

    "UiCheckbox" Choice checkbox "toggles" "Yes or no: a box to check."
    "UiCheckbox (its looks)" Choice toggle_looks "looks" "Yes or no: a switch, a button, a tab, a chip or an icon."
    "ui_switch" Choice switch "toggles" "Yes or no: a switch."
    "UiRadio" Choice radio "toggles" "One value among others: a round mark for each one."
    "UiChoice (one of)" Choice choice_one "looks" "Exactly one value among others, with any look."
    "UiChoice (some of)" Choice choice_many "looks" "Any number of values: click switches, Shift + click adds or removes one."
    "UiComboBox" Choice combo_box "pickers" "One value, in a list that opens: arrows to move, type to search."

    "UiNumber" Number number "numbers" "A number in a range: the style says how it looks."
    "UiNumberInput" Number number_input "numbers" "A number dragged or typed, with buttons to add or remove one."
    "UiSlider" Number slider "numbers" "A number on a line, by steps or not."
    "UiSlider (vertical)" Number slider_vertical "numbers" "A slider that goes up."
    "ui_range_slider" Number range_slider "numbers" "A minimum and a maximum, on the same line."
    "UiNumber (knob)" Number knob "looks" "A number on a round button."
    "ui_rating" Number rating "pickers" "A score, with stars to click."
    "ui_resettable" Number resettable "numbers" "Any editor, with an arrow that goes back to the default value."

    "UiColorButton" Picker color_button "pickers" "A color, that opens its picker when clicked."
    "UiColorPicker" Picker color_picker "pickers" "A color: its hue, its lightness, its opacity."
    "UiDatePicker" Picker date_picker "pickers" "A date, that opens a calendar when clicked: choose a day, or type it."
    "UiCalendar" Picker calendar "pickers" "A month, to choose a day, or to type a date."
    "UiKeyBinding" Picker key_binding "pickers" "Click it, then press a key: to change the controls."

    "UiButton" Action button "widgets" "Something to click, with a text, an image or any element in it."
    "ui_enable" Action enable "widgets" "Hides an element that can't be used, and keeps its space."
    "UiActions" Action actions "looks" "Some actions: buttons, a list, a menu bar, a ... button or a circle."
    "ui_menu_bar" Action menu_bar "menus" "File, Edit... each one opens its items."
    "ui_context_menu" Action context_menu "menus" "The menu of an element, with the right button or a long touch."
    "UiAreaPressable" Action area_pressable "widgets" "An invisible part to click: to make your own button."
    "UiAreaToggle" Action area_toggle "widgets" "An invisible part, on or off: to make your own checkbox."

    "UiList" List list "lists" "The elements of an iterator, one after the other."
    "UiList::with_cells" List list_grid "lists" "A grid whose elements are dragged to swap them: an inventory."
    "UiList::with_page" List list_pages "lists" "A list by pages, with arrows."
    "UiScrollList" List scroll_list "scroll" "A list that scrolls: only what is visible is made, even with a million items."
    "UiTable" List table "table" "Rows and columns, to sort and to resize."
    "UiCollection" List collection "looks" "Items with fields: a table, rows or cards."
    "ui_drag and ui_drop" List drag_and_drop "drag_and_drop" "An element dragged on another one."

    "UiSections" Section sections "looks" "Contents with a name, some of them open: tabs, a list, headers..."
    "UiCollapsing" Section collapsing "collapsing" "A header that shows or hides its content. In another one: a tree."
    "ui_accordion" Section accordion "accordion" "Headers with at most one open."
    "ui_carousel" Section carousel "carousel" "Pages shown one at a time: a click on a side or on a dot, a swipe, or the keys."
    "ui_stepper" Section stepper "navigation" "The steps of a process, to go back to a previous one."
    "ui_breadcrumb" Section breadcrumb "navigation" "Where it is, to go back to a parent."
    "UiDock" Section dock "ide" "Tabs in splits, moved and detached in windows, like an IDE."

    "ui_container" Layout container "layouts" "Elements one after the other: side by side here."
    "ui_panel" Layout panel "layouts" "A container with a background and a padding."
    "ui_group_box" Layout group_box "layouts" "A border with a title around some elements."
    "ui_grid" Layout grid "layouts" "Cells of the same size, row by row."
    "ui_flow (wrap)" Layout flow_wrap "layouts" "Goes to the next line when the line is full."
    "ui_flow (stack)" Layout flow_stack "layouts" "Elements on top of each other."
    "ui_flow (masonry)" Layout flow_masonry "masonry" "Columns of elements with different heights."
    "ui_splitter" Layout splitter "lists" "Two parts, with a bar to drag between them."
    "ui_scroll_area" Layout scroll_area "collapsing" "Any content, scrolled when it is too big."
    "ui_property" Layout property "pickers" "A name on the left, its value on the right."
    "ui_aspect_ratio" Layout aspect_ratio "layouts" "As big as it fits, at a ratio: a screen of a game."
    "ui_bar" Layout bar "bars" "A toolbar at the top, a status bar at the bottom."
    "UiArea" Layout area "widgets" "A part that is resized by its corner."
    "UiMargin" Layout margin "layouts" "More space around an element."
    "UiSeparator" Layout separator "widgets" "A line between two elements."
    "ui_align and ui_at_end" Layout align "bars" "Where the next element goes in its space."

    "UiWindow" Overlay window "window_mode" "A window to move, to resize and to close. Also as a window of the system."
    "UiLightbox" Overlay lightbox "components" "An image over the whole screen: drag to move, the wheel zooms."
    "UiFloating" Overlay floating "looks" "Over the rest: a window, a modal, a popup, a side panel or the full screen."
    "UiPopup" Overlay popup "popups" "Next to an element, with an arrow. A click out of it closes it."
    "ui_side_panel" Overlay side_panel "bars" "Slides in from a side of the screen."
    "ui_dim" Overlay dim "popups" "Darkens what is behind a modal window."
    "ui_tooltip" Overlay tooltip "popups" "A hint, when the cursor stays on an element."
    "ui_toast" Overlay toast "popups" "A short message in a corner, for a moment."
    "ui_badge" Overlay badge "bars" "A number on the corner of an element."

    "UiImage" Display image "file_explorer" "An image, stretched or at its ratio."
    "UiIcon" Display icon "widgets" "A small icon drawn with shapes, on or off."
    "UiProgressBar" Display progress_bar "progress" "How much is done, or that it is working."
    "UiProgressBar (its shapes)" Display progress_shapes "progress_shapes" "A ring, a pie, or a shade over an icon: a cooldown."
    "UiPlot" Display plot "plots" "Values as a line or as bars."
    "UiPlot::sparkline" Display sparkline "plots" "A tiny plot, in a line of text."
    "UiRepartition" Display repartition "repartitions" "The parts of a whole: a pie, a donut or a bar."
    "UiBatterie" Display batterie "input_tuto" "How much of a battery is left."

    "UiInputIcon" Input input_icon "input_icons" "A key or a button to press, with what it does."
    "UiTutoKeyboard" Input tuto_keyboard "input_keyboard" "What each key does. QWERTY, AZERTY or QWERTZ."
    "UiTutoGamepad" Input tuto_gamepad "input_devices" "What each button of a gamepad does."
    "UiTutoMouse" Input tuto_mouse "input_devices" "What each button of a mouse does."
    "UiTutoButton" Input tuto_button "input_tuto" "Only one button, with what it does."
    "UiTutoDpad" Input tuto_dpad "input_tuto" "Only the d-pad, with what it does."
    "UiTutoStick" Input tuto_stick "input_tuto" "Only a stick, with what it does."
    "UiVirtualKeyboard" Input virtual_keyboard "text_input" "Keys on the screen, that type in the focused text."
    "UiVirtualJoystick" Input virtual_joystick "game_hud" "A stick on the screen."

    "UiDialogueBox" Game dialogue "dialogue" "Who speaks, a text that appears, and some answers."
    "UiRadialMenu" Game radial_menu "radial_menu" "Actions around a circle, for a stick or a mouse."
    "ui_floating_text" Game floating_text "game_hud" "A text that rises and fades out: damage, points."
    "ui_viewport" Game viewport "viewport" "A view of another world: drag to move, the wheel zooms."

    "UiInspect" Tool inspect "inspector" "The editor of any value, from its type."
    "UiSerdeInspector" Tool serde_inspector "serde_inspector" "The fields of any value that serde can write."
    "UiSerdeEditor" Tool serde_editor "serde_inspector" "Any value as a text (RON, JSON), edited."
    "UiConsole" Tool console "inspector" "Lines, and commands to type."
    "UiCurveEditor" Tool curve_editor "curve_editor" "The points of a curve."
    "UiGradientEditor" Tool gradient_editor "timeline" "The colors of a gradient."
    "UiTimeline" Tool timeline "timeline" "Keys on tracks, along the time."
    "UiNodeGraph" Tool node_graph "node_graph" "Nodes, and wires between them."
    "UiPathBar" Tool path_bar "file_explorer" "The path of a folder: click a parent, or edit it."
    "UiFileDialog" Tool file_dialog "file_explorer" "Choose a file, on the disk or in memory."
    "UiFileExplorer" Tool file_explorer "fs_explorer" "Browse folders, and see their files."
};

/// A value for the inspectors.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hero {
    name: String,
    level: u8,
    alive: bool,
    position: (f32, f32),
    items: Vec<String>,
}

/// What is drawn over the rest, at the end of the frame: from the rectangle of the button that opened it, while it is open.
type Over = fn(&mut Draw, &mut State, Rect2, &mut bool);

/// The state of all the demos.
pub struct State {
    pub over: Option<(Rect2, Over)>,
    text: String,
    password: String,
    search: String,
    notes: String,
    code: String,
    on: bool,
    bold: bool,
    selected: usize,
    selected_row: Option<usize>,
    many: Vec<usize>,
    open: Vec<usize>,
    accordion: Option<usize>,
    collapsed: [bool; 2],
    page: usize,
    slide: usize,
    step: usize,
    path: Vec<&'static str>,
    value: float,
    range: (float, float),
    split: float,
    stars: u32,
    color: Color,
    date: Date,
    key: UiInputButton,
    slots: [&'static str; 8],
    clicks: u32,
    chosen: String,
    dock: UiDock<&'static str>,
    lightbox: UiLightbox,
    texture: Texture,
    joystick: Vec2,
    line: usize,
    camera: Option<UiCamera>,
    hero: Hero,
    serde_editor: UiSerdeEditor,
    console: UiConsole,
    curve: Vec<Vec2>,
    gradient: Vec<(float, Color)>,
    time: float,
    tracks: Vec<UiTrack>,
    nodes: Vec<UiNode>,
    links: Vec<UiLink>,
    dir: String,
    address: String,
    files: UiMemoryFileSystem,
    file_dialog: UiFileDialog,
    disk: hexga_io::FsMemory,
    file_explorer: UiFileExplorer,
}
impl State {
    pub fn new() -> Self {
        let files = [("/game/readme.md", "# A game"), ("/game/src/main.rs", "fn main() {}"), ("/game/assets/hero.txt", "@"), ("/game/assets/levels/1.txt", "#######")];
        let disk = hexga_io::FsMemory::default();
        for (path, text) in files {
            disk.write_bytes_at(path, text.as_bytes()).expect("written in memory");
        }
        let mut console = UiConsole::new().with_commands(["help", "spawn", "clear"]);
        console.log("Type a command.");
        Self {
            over: None,
            text: "Ferris".into(),
            password: "secret".into(),
            search: String::new(),
            notes: "Several lines.\nThe text scrolls\nto keep the cursor\nin view.".into(),
            code: "fn main() {\n    // A comment.\n    let answer = 42;\n    println!(\"{answer}\");\n}".into(),
            on: true,
            bold: true,
            selected: 1,
            selected_row: Some(0),
            many: vec![0, 2],
            open: vec![0],
            accordion: Some(0),
            collapsed: [true, true],
            page: 0,
            slide: 0,
            step: 1,
            path: vec!["Home", "Games", "Hexga"],
            value: 0.6,
            range: (0.25, 0.75),
            split: 0.4,
            stars: 3,
            color: Color::rgba(0.2, 0.55, 0.9, 1.),
            date: Date::new(2026, 12, 25).unwrap_or_default(),
            key: UiInputButton::Key(KeyCode::Space),
            slots: ["Axe", "Bow", "", "Key", "", "Map", "Gem", ""],
            clicks: 0,
            chosen: "nothing".into(),
            lightbox: UiLightbox::new(),
            dock: UiDock::new(UiDockNode::split_x(0.35, UiDockNode::tab("Files"), UiDockNode::tabs(["Code", "Notes"]))),
            texture: Texture::load_from_bytes(include_bytes!("../data_driven/design/ferris.png")).expect("the image of the demo"),
            joystick: Vec2::ZERO,
            line: 0,
            camera: None,
            hero: Hero { name: "Ferris".into(), level: 3, alive: true, position: (12.5, -4.), items: vec!["Rope".into(), "Potion".into()] },
            serde_editor: UiSerdeEditor::new().with_tree_lines(3).with_lines(6),
            console,
            curve: vec![vec2(0., 0.), vec2(0.3, 0.6), vec2(1., 1.)],
            gradient: vec![(0., Color::rgba(0.1, 0.2, 0.6, 1.)), (0.5, Color::rgba(0.9, 0.4, 0.3, 1.)), (1., Color::rgba(1., 0.9, 0.5, 1.))],
            time: 1.,
            tracks: vec![UiTrack::new("Position", [0., 1., 2.5]), UiTrack::new("Color", [1.5, 3.5])],
            nodes: Vec::new(),
            links: vec![UiLink { from: (0, 0), to: (1, 0) }],
            dir: "/game/assets/levels".into(),
            address: String::new(),
            files: UiMemoryFileSystem::new(files),
            file_dialog: UiFileDialog::new("/game"),
            disk,
            file_explorer: UiFileExplorer::new("/game"),
        }
    }
}

const COLORS: [Color; 5] = [Color::rgba(0.05, 0.19, 0.7, 1.), Color::rgba(0.7, 0.1, 0.13, 1.), Color::rgba(0.07, 0.45, 0.17, 1.), Color::rgba(0.78, 0.45, 0.05, 1.), Color::rgba(0.32, 0.13, 0.7, 1.)];
const LEVELS: &[(usize, &str)] = &[(0, "Easy"), (1, "Normal"), (2, "Hard")];
const QUALITIES: &[&str] = &["Low", "Medium", "High", "Ultra"];
const NAMES: &[&str] = &["Ada", "Alan", "Barbara", "Dennis", "Grace", "Ken", "Linus", "Margaret", "Tim"];
const RECENT: &[UiMenuItem] = &[UiMenuItem::new("island.map"), UiMenuItem::new("cave.map")];
const FILE: &[UiMenuItem] = &[UiMenuItem::new("New").with_shortcut("Ctrl+N"), UiMenuItem::new("Recent").with_children(RECENT), UiMenuItem::SEPARATOR, UiMenuItem::new("Quit")];
const EDIT: &[UiMenuItem] = &[UiMenuItem::new("Undo").with_shortcut("Ctrl+Z"), UiMenuItem::new("Redo").with_enabled(false)];
const PARTS: &[(&str, float)] = &[("Code", 45.), ("Art", 25.), ("Music", 20.), ("Tests", 10.)];
const LINES: &[(&str, &str, &[&str])] = &[("Guard", "Halt! Who goes there?", &[]), ("Guard", "Do you want to come in?", &["Yes", "No"])];

/// A size on both sides, from the smallest side of the viewport.
fn square(side: float) -> UiVec {
    UiVec::splat(UiFloat::viewport_min(side))
}
/// All the width, and this height.
fn high(height: float) -> UiVec {
    UiVec::new(UiFloat::ZERO, UiFloat::viewport_min(height))
}

// Text

fn text(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiText::title("A title"));
    ui.ui_add(UiText::new("A body"));
    ui.ui_add(UiText::caption("A caption"));
}
fn markdown(ui: &mut Draw, s: &mut State) {
    let clicked = ui.ui_markdown("Some **bold**, *italic*, `code`\n- a list\n- a [link](https://example.com)").value;
    s.chosen = clicked.unwrap_or(std::mem::take(&mut s.chosen));
}
fn text_input(ui: &mut Draw, s: &mut State) {
    ui.ui_text_input(&mut s.text);
    ui.ui_add(UiText::caption(ui_format!("Hello {}!", s.text)));
}
fn password(ui: &mut Draw, s: &mut State) {
    UiTextInput::password().show(ui, &mut s.password);
}
fn search(ui: &mut Draw, s: &mut State) {
    UiTextInput::search().with_placeholder("Search a name").show(ui, &mut s.search);
    for name in NAMES.iter().filter(|name| name.to_lowercase().starts_with(&s.search.to_lowercase())) {
        ui.ui_add(UiText::caption(*name));
    }
}
fn multiline(ui: &mut Draw, s: &mut State) {
    UiTextInput::multiline(3).with_placeholder("Notes").show(ui, &mut s.notes);
}
fn code(ui: &mut Draw, s: &mut State) {
    UiTextInput::code(5).show(ui, &mut s.code);
}

// One of, some of

fn checkbox(ui: &mut Draw, s: &mut State) {
    ui.ui_checkbox(&mut s.on, "Fullscreen");
}
fn toggle_looks(ui: &mut Draw, s: &mut State) {
    let mut looks = ui.ui_flow(UiVec::ZERO, UiFlow::WRAP);
    for look in UiToggleLook::ALL {
        s.on = looks.ui_add(UiCheckbox::new(s.on).with_text(look.name()).with_look(*look)).value.checked;
    }
}
fn switch(ui: &mut Draw, s: &mut State) {
    ui.ui_switch(&mut s.on, "Fullscreen");
}
fn radio(ui: &mut Draw, s: &mut State) {
    for (level, name) in LEVELS {
        ui.ui_radio(&mut s.selected, *level, *name);
    }
}
fn choice_one(ui: &mut Draw, s: &mut State) {
    // `selected` is a `usize`: always one.
    UiChoice::new(LEVELS).with_look(UiChoiceLook::Button).show(ui, &mut s.selected);
    UiChoice::new(LEVELS).with_look(UiChoiceLook::Tab).show(ui, &mut s.selected);
    UiChoice::new(LEVELS).with_look(UiChoiceLook::Arrows).show(ui, &mut s.selected);
}
fn choice_many(ui: &mut Draw, s: &mut State) {
    // `many` is a `Vec<usize>`: any number of them.
    UiChoice::new(LEVELS).with_look(UiChoiceLook::Chip).show(ui, &mut s.many);
    UiChoice::new(LEVELS).with_look(UiChoiceLook::Mark).show(ui, &mut s.many);
}
fn combo_box(ui: &mut Draw, s: &mut State) {
    ui.ui_combo_box(&mut s.selected, QUALITIES);
}

// Number

fn number(ui: &mut Draw, s: &mut State) {
    ui.ui_number(&mut s.value, 0. ..=1.);
}
fn number_input(ui: &mut Draw, s: &mut State) {
    let input = UiNumberInput::new(s.stars as float).with_range(0., 9.).with_continuity(Continuity::Discrete).with_buttons();
    s.stars = input.show(ui).value.value as u32;
}
fn slider(ui: &mut Draw, s: &mut State) {
    ui.ui_slider(&mut s.value, 0. ..=1.);
    let steps = UiSlider::new(s.stars as float, 0., 5.).with_continuity(Continuity::Discrete).with_value_shown(0);
    s.stars = ui.ui_add(steps).value.value as u32;
}
fn slider_vertical(ui: &mut Draw, s: &mut State) {
    let size = UiVec::new(UiFloat::viewport_min(0.05), UiFloat::ZERO);
    s.value = ui.ui_add(UiSlider::new(s.value, 0., 1.).with_vertical(true).with_size(size)).value.value;
}
fn range_slider(ui: &mut Draw, s: &mut State) {
    ui.ui_range_slider(&mut s.range.0, &mut s.range.1, 0. ..=1.);
    ui.ui_add(UiText::caption(ui_format!("{:.2} to {:.2}", s.range.0, s.range.1)));
}
fn knob(ui: &mut Draw, s: &mut State) {
    s.value = ui.ui_add(UiNumber::new(s.value).with_range(0., 1.).with_look(UiNumberLook::Knob)).value.value;
}
fn rating(ui: &mut Draw, s: &mut State) {
    ui.ui_rating(&mut s.stars, 5);
}
fn resettable(ui: &mut Draw, s: &mut State) {
    ui.ui_resettable(&mut s.value, 0.5, |ui, value| ui.ui_slider(value, 0. ..=1.));
}

// Picker

fn color_button(ui: &mut Draw, s: &mut State) {
    ui.ui_color(&mut s.color);
}
fn color_picker(ui: &mut Draw, s: &mut State) {
    ui.ui_set_next_size(UiVec::ZERO);
    s.color = ui.ui_add(UiColorPicker::new(s.color).with_alpha(true)).value;
}
fn date_picker(ui: &mut Draw, s: &mut State) {
    ui.ui_date(&mut s.date);
}
fn calendar(ui: &mut Draw, s: &mut State) {
    ui.ui_set_next_size(UiVec::ZERO);
    s.date = ui.ui_add(UiCalendar::new(s.date)).value.date;
}
fn key_binding(ui: &mut Draw, s: &mut State) {
    if let Some(key) = ui.ui_add(UiKeyBinding::new(s.key.clone())).value {
        s.key = key;
    }
}

// Action

fn button(ui: &mut Draw, s: &mut State) {
    if ui.ui_button("Click me").is_clicked() {
        s.clicks += 1;
    }
    ui.ui_add(UiText::caption(ui_format!("Clicked {} times", s.clicks)));
}
fn enable(ui: &mut Draw, s: &mut State) {
    ui.ui_checkbox(&mut s.on, "Enabled");
    ui.ui_enable(s.on, UiButton::new(UiText::new("Save")));
    ui.ui_add(UiText::caption("Under it"));
}
fn actions(ui: &mut Draw, s: &mut State) {
    if let Some(item) = ui.ui_actions(FILE) {
        s.chosen = item.label.into();
    }
    ui.ui_add(UiText::caption(ui_format!("Chosen: {}", s.chosen)));
}
fn menu_bar(ui: &mut Draw, s: &mut State) {
    if let Some(item) = ui.ui_menu_bar(&[("File", FILE), ("Edit", EDIT)]) {
        s.chosen = item.label.into();
    }
    ui.ui_add(UiText::caption(ui_format!("Chosen: {}", s.chosen)));
}
fn context_menu(ui: &mut Draw, s: &mut State) {
    let file = ui.ui_button("Right click me");
    if let Some(item) = ui.ui_context_menu(&file.value, EDIT) {
        s.chosen = item.label.into();
    }
    ui.ui_add(UiText::caption(ui_format!("Chosen: {}", s.chosen)));
}
fn area_pressable(ui: &mut Draw, s: &mut State) {
    let area = ui.ui_add(UiAreaPressable::new(high(0.08)));
    s.clicks += area.is_clicked() as u32;
    // Its look is yours.
    ui.ui_fill(&area.rect, COLORS[s.clicks as usize % COLORS.len()].faded(0.4 + 0.6 * area.value.look.hover));
}
fn area_toggle(ui: &mut Draw, s: &mut State) {
    let area = ui.ui_add(UiAreaToggle::new(s.on, high(0.08)));
    s.on = area.value.checked;
    ui.ui_fill(&area.rect, if s.on { COLORS[2] } else { COLORS[1] });
}

// List

fn list(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiList::new(NAMES.iter().map(|name| UiText::new(*name))));
}
fn list_grid(ui: &mut Draw, s: &mut State) {
    let slots = s.slots.iter().map(|item| UiButton::new(UiText::caption(*item)));
    let list = ui.ui_add(UiList::new(slots).with_cells(square(0.08)).with_draggable(true)).value;
    if let Some((a, b)) = list.swap {
        s.slots.swap(a, b);
    }
}
fn list_pages(ui: &mut Draw, s: &mut State) {
    let names = NAMES.iter().map(|name| UiText::new(*name));
    s.page = ui.ui_add(UiList::new(names).with_page(s.page, 3)).value.page;
}
fn scroll_list(ui: &mut Draw, _: &mut State) {
    let list = UiScrollList::new(0..1_000_000, high(0.05));
    ui.ui_scroll_list(&list, |ui, index, _| ui.ui_button(ui_format!("Item {index}")));
}
fn table(ui: &mut Draw, s: &mut State) {
    let table = UiTable::new(&["Name", "Letters"], NAMES.len()).with_selected(s.selected_row).with_size(UiVec::ZERO);
    let output = table.show(ui, |ui, row, column| {
        match column {
            0 => ui.ui_text(NAMES[row]),
            _ => ui.ui_text(NAMES[row].len()),
        };
    });
    s.selected_row = output.value.clicked.or(s.selected_row);
}
fn collection(ui: &mut Draw, s: &mut State) {
    let cards = UiCollection::new(&["Name", "Letters"], NAMES.len()).with_look(UiCollectionLook::Cards).with_selected(s.selected_row).with_size(UiVec::ZERO);
    let output = cards.show(ui, |ui, item, field| {
        match field {
            0 => ui.ui_text(NAMES[item]),
            _ => ui.ui_text(NAMES[item].len()),
        };
    });
    s.selected_row = output.value.clicked.or(s.selected_row);
}
fn drag_and_drop(ui: &mut Draw, s: &mut State) {
    let from = ui.ui_button("Drag me");
    ui.ui_drag(&from.value, from.rect, 0);
    let to = ui.ui_group_box(high(0.1), ui_format!("Dropped {} times", s.clicks)).rect();
    if ui.ui_drop(to).is_some() {
        s.clicks += 1;
    }
}

// Sections

fn sections(ui: &mut Draw, s: &mut State) {
    // Another look with the same code: see `UiSectionsLook`.
    UiSections::new(LEVELS).with_look(UiSectionsLook::Tab).show(ui, &mut s.open, |ui, level| {
        ui.ui_text(ui_format!("The content of {}", LEVELS[*level].1));
    });
}
fn collapsing(ui: &mut Draw, s: &mut State) {
    if let Some(mut world) = ui.ui_collapsing("World", &mut s.collapsed[0]) {
        world.ui_text("Light");
        if let Some(mut player) = world.ui_collapsing("Player", &mut s.collapsed[1]) {
            player.ui_text("Sword");
        }
    }
}
fn accordion(ui: &mut Draw, s: &mut State) {
    for (index, question) in ["What is it?", "Is it fast?"].into_iter().enumerate() {
        if let Some(mut answer) = ui.ui_accordion(&mut s.accordion, index, question) {
            answer.ui_text("A good question.");
        }
    }
}
fn carousel(ui: &mut Draw, s: &mut State) {
    let mut page = ui.ui_carousel(UiVec::ZERO, &mut s.slide, &["Shop", "Map", "Settings"]);
    let slide = s.slide;
    page.ui_align(UiAlign::CENTER).ui_title(ui_format!("Page {}", slide + 1));
}
fn stepper(ui: &mut Draw, s: &mut State) {
    let steps = ["Account", "Theme", "Done"];
    s.step = ui.ui_stepper(&steps, s.step).value.unwrap_or(s.step);
    if ui.ui_button("Next").is_clicked() {
        s.step = (s.step + 1) % steps.len();
    }
}
fn breadcrumb(ui: &mut Draw, s: &mut State) {
    if let Some(parent) = ui.ui_breadcrumb(&s.path).value {
        s.path.truncate(parent + 1);
    }
    if ui.ui_button("Open a folder").is_clicked() {
        s.path.push("Folder");
    }
}
fn dock(ui: &mut Draw, s: &mut State) {
    ui.ui_dock(&mut s.dock, |ui, tab| {
        ui.ui_text(ui_format!("The content of {tab}"));
    });
}

// Layout

fn container(ui: &mut Draw, _: &mut State) {
    let mut row = ui.ui_container(high(0.06), UiSeparatorAxis::X);
    for name in &NAMES[..3] {
        row.ui_text(*name);
    }
}
fn panel(ui: &mut Draw, _: &mut State) {
    let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
    panel.ui_title("A panel");
    panel.ui_text("Its content");
}
fn group_box(ui: &mut Draw, s: &mut State) {
    let mut group = ui.ui_group_box(UiVec::ZERO, "Screen");
    group.ui_checkbox(&mut s.on, "Fullscreen");
    group.ui_checkbox(&mut s.bold, "Vertical sync");
}
fn grid(ui: &mut Draw, _: &mut State) {
    let mut grid = ui.ui_grid(UiVec::ZERO, square(0.06));
    for index in 0..18 {
        let cell = grid.ui_alloc(UiVec::ZERO).rect;
        grid.ui_fill(&cell, COLORS[index % COLORS.len()]);
    }
}
fn flow_wrap(ui: &mut Draw, _: &mut State) {
    let mut words = ui.ui_flow(UiVec::ZERO, UiFlow::WRAP);
    for name in NAMES {
        words.ui_text(*name);
    }
}
fn flow_stack(ui: &mut Draw, _: &mut State) {
    let mut layers = ui.ui_flow(UiVec::ZERO, UiFlow::Stack);
    let whole = layers.ui_alloc(UiVec::ZERO).rect;
    layers.ui_fill(&whole, COLORS[0].faded(0.4));
    layers.ui_align(UiAlign::CENTER).ui_title("Game over");
    layers.ui_align(UiAlign::BOTTOM).ui_add(UiText::caption("Press a key"));
}
fn flow_masonry(ui: &mut Draw, _: &mut State) {
    let mut wall = ui.ui_flow(UiVec::ZERO, UiFlow::masonry(3));
    for (index, height) in [0.05, 0.08, 0.04, 0.07, 0.05, 0.09, 0.06].into_iter().enumerate() {
        let brick = wall.ui_alloc(high(height)).rect;
        wall.ui_fill(&brick, COLORS[index % COLORS.len()]);
    }
}
fn splitter(ui: &mut Draw, s: &mut State) {
    let [left, right] = ui.ui_splitter(UiVec::ZERO, UiSeparatorAxis::X, &mut s.split);
    ui.ui_panel_in(&left, UiSeparatorAxis::Y).ui_text("Left");
    ui.ui_panel_in(&right, UiSeparatorAxis::Y).ui_text("Right");
}
fn scroll_area(ui: &mut Draw, _: &mut State) {
    let mut area = ui.ui_scroll_area(UiVec::ZERO);
    for name in NAMES {
        area.ui_button(*name);
    }
}
fn property(ui: &mut Draw, s: &mut State) {
    ui.ui_property("Name").ui_text_input(&mut s.text);
    ui.ui_property("Volume").ui_slider(&mut s.value, 0. ..=1.);
}
fn aspect_ratio(ui: &mut Draw, _: &mut State) {
    let mut screen = ui.ui_aspect_ratio(UiVec::ZERO, 16. / 9., UiAlign::CENTER);
    let rect = screen.rect();
    screen.ui_fill(&rect, COLORS[0].faded(0.4));
    screen.ui_text("16:9");
}
fn bar(ui: &mut Draw, s: &mut State) {
    {
        let mut tools = ui.ui_bar(false);
        s.clicks += tools.ui_set_next_size(UiVec::new(UiFloat::viewport_min(0.1), UiFloat::ZERO)).ui_button("Add").is_clicked() as u32;
    }
    {
        let mut status = ui.ui_bar(true);
        status.ui_add(UiText::caption("Ready"));
        status.ui_at_end().ui_add(UiText::caption(ui_format!("{} items", s.clicks)));
    }
    ui.ui_text("Between them");
}
fn area(ui: &mut Draw, _: &mut State) {
    let mut area = ui.ui_area(&UiArea::new(square(0.12)).with_max(square(0.3)).resizable());
    let rect = area.rect();
    area.ui_fill(&rect, COLORS[0].faded(0.4));
    area.ui_text("Resize me");
}
fn margin(ui: &mut Draw, _: &mut State) {
    ui.ui_button("As usual");
    ui.ui_add(UiMargin::new(square(0.02), UiButton::new(UiText::new("With a margin"))));
}
fn separator(ui: &mut Draw, _: &mut State) {
    ui.ui_text("Before");
    ui.ui_separator();
    ui.ui_text("After");
}
fn align(ui: &mut Draw, _: &mut State) {
    ui.ui_text("On the left");
    ui.ui_align(UiAlign::CENTER).ui_text("In the middle");
    ui.ui_at_end().ui_text("At the end");
}

// Over the rest

fn window(ui: &mut Draw, s: &mut State) {
    let button = ui.ui_button("Open a window");
    if button.is_clicked() {
        s.over = Some((button.rect, window_over));
    }
}
fn window_over(ui: &mut Draw, s: &mut State, _: Rect2, open: &mut bool) {
    let window = UiWindow::new(UiText::title("A window")).with_align(UiAlign::CENTER).with_switchable(true);
    if let Some(mut window) = ui.ui_window(&window, open) {
        window.ui_checkbox(&mut s.on, "Fullscreen");
    }
}
fn lightbox(ui: &mut Draw, s: &mut State) {
    let small = ui.ui_button("Open the image");
    if small.is_clicked() {
        s.lightbox.open();
        s.over = Some((small.rect, lightbox_over));
    }
}
fn lightbox_over(ui: &mut Draw, s: &mut State, _: Rect2, open: &mut bool) {
    // The size of the image, in its pixels.
    let size = vec2(640., 400.);
    s.lightbox.show(ui, size, |_, rect| {
        Draw.quad().rect(rect).color(Color::rgb(0.2, 0.45, 0.7));
        Draw.circle().center(rect.center()).radius(rect.size.y * 0.3).color(Color::rgb(1., 0.8, 0.3));
    });
    *open = s.lightbox.open;
}
fn floating(ui: &mut Draw, s: &mut State) {
    ui.ui_combo_box(&mut s.selected, &UiFloatingLook::ALL.iter().map(|look| look.name()).collect::<Vec<_>>());
    let button = ui.ui_button("Open");
    if button.is_clicked() {
        s.over = Some((button.rect, floating_over));
    }
}
fn floating_over(ui: &mut Draw, s: &mut State, source: Rect2, open: &mut bool) {
    let look = UiFloatingLook::ALL[s.selected % UiFloatingLook::ALL.len()];
    if let Some(mut content) = UiFloating::new("Options").with_source(source).with_look(look).show(ui, open) {
        content.ui_checkbox(&mut s.on, "Fullscreen");
        content.ui_add(UiText::caption("Escape closes it"));
    }
}
fn popup(ui: &mut Draw, s: &mut State) {
    let button = ui.ui_button("Share");
    if button.is_clicked() {
        s.over = Some((button.rect, popup_over));
    }
}
fn popup_over(ui: &mut Draw, _: &mut State, source: Rect2, open: &mut bool) {
    if let Some(mut popup) = ui.ui_popup(source, open) {
        popup.ui_title("Share");
        popup.ui_button("Copy the link");
    }
}
fn side_panel(ui: &mut Draw, s: &mut State) {
    let button = ui.ui_button("Settings");
    if button.is_clicked() {
        s.over = Some((button.rect, side_panel_over));
    }
}
fn side_panel_over(ui: &mut Draw, s: &mut State, _: Rect2, open: &mut bool) {
    if let Some(mut side) = ui.ui_side_panel(UiSide::Right, UiFloat::viewport_min(0.5), open) {
        side.ui_title("Settings");
        side.ui_property("Volume").ui_slider(&mut s.value, 0. ..=1.);
    }
}
fn dim(ui: &mut Draw, s: &mut State) {
    let button = ui.ui_button("Delete");
    if button.is_clicked() {
        s.over = Some((button.rect, dim_over));
    }
}
fn dim_over(ui: &mut Draw, _: &mut State, _: Rect2, open: &mut bool) {
    ui.ui_dim(0.7);
    let window = UiWindow::new(UiText::title("Delete?")).with_align(UiAlign::CENTER);
    let mut answered = false;
    if let Some(mut window) = ui.ui_window(&window, open) {
        answered = window.ui_button("Yes").is_clicked() | window.ui_button("No").is_clicked();
    }
    *open &= !answered;
}
fn tooltip(ui: &mut Draw, _: &mut State) {
    let button = ui.ui_button("Stay on me");
    ui.ui_tooltip(button.id, "A hint");
}
fn toast(ui: &mut Draw, _: &mut State) {
    if ui.ui_button("Save").is_clicked() {
        ui.ui_toast("Saved");
    }
}
fn badge(ui: &mut Draw, s: &mut State) {
    let mail = ui.ui_add(UiMargin::new(square(0.02), UiButton::new(UiText::new("Mail"))));
    s.clicks += mail.is_clicked() as u32;
    ui.ui_badge(mail.rect, s.clicks);
}

// Display

fn image(ui: &mut Draw, s: &mut State) {
    ui.ui_add(UiImage::new(&s.texture, UiVec::ZERO).with_aspect(s.texture.size().to_float()));
}
fn icon(ui: &mut Draw, s: &mut State) {
    s.on = ui.ui_add(UiCheckbox::new(s.on).with_label(UiIcon::PIN.with_on(s.on)).with_look(UiToggleLook::Icon)).value.checked;
    ui.ui_add(UiIcon::MORE.with_size(square(0.05)));
}
fn progress_bar(ui: &mut Draw, _: &mut State) {
    let value = (ui.ui_time() * 0.2).fract();
    ui.ui_progress_bar(value);
    ui.ui_add(UiProgressBar::indeterminate());
}
fn progress_shapes(ui: &mut Draw, _: &mut State) {
    let value = (ui.ui_time() * 0.2).fract();
    let mut row = ui.ui_flow(UiVec::ZERO, UiFlow::WRAP);
    row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Ring).with_size(square(0.1)));
    row.ui_add(UiProgressBar::new(value).with_shape(UiProgressShape::Pie).with_size(square(0.1)));
    row.ui_add(UiProgressBar::indeterminate().with_shape(UiProgressShape::Ring).with_size(square(0.1)));
}
fn plot(ui: &mut Draw, _: &mut State) {
    let time = ui.ui_time();
    let values: Vec<float> = (0..60).map(|i| (time + i as float * 0.15).sin()).collect();
    ui.ui_add(UiPlot::new(&values).with_range(-1., 1.).with_size(high(0.1)));
    ui.ui_add(UiPlot::new(&[3., 5., 2., 8., 6., 9., 4.]).with_kind(UiPlotKind::Bar).with_size(UiVec::ZERO));
}
fn sparkline(ui: &mut Draw, _: &mut State) {
    let mut row = ui.ui_container(high(0.04), UiSeparatorAxis::X);
    row.ui_text("Sales");
    row.ui_add(UiPlot::sparkline(&[3., 5., 2., 8., 6., 9., 4., 7.]));
}
fn repartition(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiRepartition::new(PARTS).with_shape(UiRepartitionShape::Bar).with_size(high(0.03)));
    ui.ui_add(UiRepartition::new(PARTS).with_shape(UiRepartitionShape::Donut).with_legend(true).with_size(UiVec::ZERO));
}
fn batterie(ui: &mut Draw, s: &mut State) {
    ui.ui_add(UiBatterie::new(s.value).with_percent(true));
    ui.ui_slider(&mut s.value, 0. ..=1.);
}

// Keys and devices

fn input_icon(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiInputIcon::new(KeyCode::E).with_text("Open"));
    ui.ui_add(UiInputIcon::new(MouseButton::Left).with_text("Shoot"));
    // For the device used last.
    let device = ui.ui_device();
    ui.ui_add(UiInputIcon::prompt(device, KeyCode::Escape, GamepadButton::East).with_text("Back"));
}
fn tuto_keyboard(ui: &mut Draw, _: &mut State) {
    let labels = [(KeyCode::W, "Forward"), (KeyCode::E, "Open"), (KeyCode::Space, "Jump")];
    ui.ui_add(UiTutoKeyboard::new().with_labels(&labels).with_size(UiVec::ZERO));
}
fn tuto_gamepad(ui: &mut Draw, _: &mut State) {
    let labels = [(GamepadButton::South, "Jump"), (GamepadButton::West, "Attack")];
    ui.ui_add(UiTutoGamepad::new().with_labels(&labels).with_size(UiVec::ZERO));
}
fn tuto_mouse(ui: &mut Draw, _: &mut State) {
    let labels = [(MouseButton::Left, "Shoot"), (MouseButton::Right, "Aim")];
    ui.ui_add(UiTutoMouse::new().with_labels(&labels).with_size(UiVec::ZERO));
}
fn tuto_button(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiTutoButton::new(KeyCode::Space).with_label("Jump"));
    ui.ui_add(UiTutoButton::new(GamepadButton::West).with_label("Attack"));
}
fn tuto_dpad(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiTutoDpad::new().with_texts(&["Torch", "Potion", "Previous", "Next"]));
}
fn tuto_stick(ui: &mut Draw, _: &mut State) {
    ui.ui_add(UiTutoStick::left().with_label("Move"));
}
fn virtual_keyboard(ui: &mut Draw, s: &mut State) {
    ui.ui_text_input(&mut s.text);
    ui.ui_add(UiVirtualKeyboard::new().with_size(UiVec::ZERO));
}
fn virtual_joystick(ui: &mut Draw, s: &mut State) {
    s.joystick = ui.ui_add(UiVirtualJoystick::new().with_size(square(0.14))).value;
    ui.ui_add(UiText::caption(ui_format!("{:.2}, {:.2}", s.joystick.x, s.joystick.y)));
}

// Game

fn dialogue(ui: &mut Draw, s: &mut State) {
    let (speaker, text, choices) = LINES[s.line];
    // Another id for each line: it appears again.
    ui.ui_id(s.line);
    let dialogue = ui.ui_add(UiDialogueBox::new(text).with_speaker(speaker).with_choices(choices).with_size(UiVec::ZERO)).value;
    if dialogue.next || dialogue.choice.is_some() {
        s.line = (s.line + 1) % LINES.len();
    }
}
fn radial_menu(ui: &mut Draw, s: &mut State) {
    let actions = ["Heal", "Attack", "Flee", "Magic"];
    if let Some(action) = ui.ui_add(UiRadialMenu::new(&actions).with_size(UiVec::ZERO)).value.chosen {
        s.chosen = actions[action].into();
    }
}
fn floating_text(ui: &mut Draw, _: &mut State) {
    let (age, middle) = (Duration::from_secs(ui.ui_time() % 1.5), ui.ui_remaining().center());
    ui.ui_floating_text(middle, "-12", age, Duration::from_secs(1.2));
}
fn viewport(ui: &mut Draw, s: &mut State) {
    let unit = ui.ui_root().size.y / 20.;
    let camera = s.camera.get_or_insert(UiCamera::new().with_zoom(unit).with_rotation(Angle::ZERO));
    let mut world = ui.ui_viewport(UiVec::ZERO, camera);
    for (index, color) in COLORS.into_iter().enumerate() {
        world.ui_fill(&Rect2::new(vec2(index as float - 2.5, (index % 2) as float - 1.), Vec2::splat(0.9)), color);
    }
}

// Tool

fn inspect(ui: &mut Draw, s: &mut State) {
    // Your types too: implement the trait `UiInspect`.
    ui.ui_inspect(&mut s.on, "Alive");
    ui.ui_inspect(&mut s.text, "Name");
    ui.ui_inspect(&mut s.color, "Color");
    ui.ui_inspect(&mut s.date, "Birthday");
}
fn serde_inspector(ui: &mut Draw, s: &mut State) {
    ui.ui_scroll_area(UiVec::ZERO).ui_serde(&mut s.hero, "Hero");
}
fn serde_editor(ui: &mut Draw, s: &mut State) {
    s.serde_editor.show(&mut *ui.ui_scroll_area(UiVec::ZERO), &mut s.hero);
}
fn console(ui: &mut Draw, s: &mut State) {
    if let Some(command) = s.console.show(ui, UiVec::ZERO) {
        s.console.log(format!("Unknown command: {command}"));
    }
}
fn curve_editor(ui: &mut Draw, s: &mut State) {
    UiCurveEditor::new().with_size(UiVec::ZERO).show(ui, &mut s.curve);
}
fn gradient_editor(ui: &mut Draw, s: &mut State) {
    UiGradientEditor::new().show(ui, &mut s.gradient);
}
fn timeline(ui: &mut Draw, s: &mut State) {
    UiTimeline::new(4.).show(ui, &mut s.time, &mut s.tracks);
}
fn node_graph(ui: &mut Draw, s: &mut State) {
    if s.nodes.is_empty() {
        let unit = ui.ui_root().size.y;
        s.nodes = vec![UiNode::new("Color", vec2(0.02, 0.02) * unit).with_outputs(["Rgba"]), UiNode::new("Screen", vec2(0.2, 0.06) * unit).with_inputs(["Color"])];
    }
    UiNodeGraph::new().show(ui, &mut s.nodes, &mut s.links);
}
fn path_bar(ui: &mut Draw, s: &mut State) {
    if let Some(dir) = UiPathBar::new().show(ui, &s.dir, &mut s.address).value {
        s.dir = dir;
    }
}
fn file_dialog(ui: &mut Draw, s: &mut State) {
    if let Some(path) = s.file_dialog.show(ui, &s.files, UiVec::ZERO) {
        ui.ui_toast(path);
    }
}
fn file_explorer(ui: &mut Draw, s: &mut State) {
    s.file_explorer.show(ui, &s.disk, UiVec::ZERO);
}
