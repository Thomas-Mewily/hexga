//! The layout of an IDE with a dock of `hexga_ui`: a file explorer on the left, two codes side by side on the right, a
//! terminal under them. The parts are resized, moved, and detached in windows.
//!
//! - Drag a bar between two parts to resize them: over it, the cursor shows which way ([`UiCursor`]: the ui asks for it, the
//!   engine shows it), like over a text or while a tab is dragged.
//! - Drag a tab by its title: drop it on a square of the cross shown in a part (a side to split it, the middle to add a tab),
//!   or among the titles of a part.
//! - Drop it anywhere else to detach it in a window. Tabs can be dropped in a window too.
//! - Double click a title (or its menu, with the right button) to detach it, or to dock it back. Close a window to dock its tabs
//!   back.
//! - `View`: reset the layout, or detach the tabs in their own windows (on desktop).
//!
//! Run with `cargo run -p hexga_ui --example ide`
use hexga_engine::prelude::*;
use std::fmt;

/// The files of the project: their name, and their code.
const FILES: [(&str, &str); 5] = [
    ("main.rs", "use hexga_engine::prelude::*;\n\nmod player;\n\n#[hexga_engine::main]\nasync fn main() {\n    let mut player = player::Player::new();\n    loop {\n        AppLoop.next_frame().await;\n        player.update();\n        player.draw();\n    }\n}\n"),
    ("player.rs", "use hexga_engine::prelude::*;\n\n/// The hero of the game.\npub struct Player {\n    pub pos: Vec2,\n    pub speed: float,\n    pub life: u32,\n}\nimpl Player {\n    pub fn new() -> Self {\n        Self { pos: Vec2::ZERO, speed: 4., life: 3 }\n    }\n    pub fn update(&mut self) {\n        // Moved by the arrows.\n        self.pos.x += self.speed;\n    }\n    pub fn draw(&self) {}\n}\n"),
    ("level.rs", "/// A level: its tiles, and where the player starts.\npub struct Level {\n    pub tiles: Vec<u8>,\n    pub width: usize,\n    pub start: (usize, usize),\n}\nimpl Level {\n    pub fn tile(&self, x: usize, y: usize) -> u8 {\n        self.tiles[y * self.width + x]\n    }\n}\n"),
    ("Cargo.toml", "[package]\nname = \"game\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nhexga_engine = \"*\"\n"),
    ("README.md", "# Game\n\nA small game made with Hexga.\n\nRun it with `cargo run`.\n"),
];

/// A part of the IDE: a tab of the dock.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tab {
    Explorer,
    Search,
    /// A file of [`FILES`].
    File(usize),
    Terminal,
    Problems,
    Output,
}
/// Its title.
impl fmt::Display for Tab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Explorer => write!(f, "Explorer"),
            Self::Search => write!(f, "Search"),
            Self::File(file) => write!(f, "{}", FILES[*file].0),
            Self::Terminal => write!(f, "Terminal"),
            Self::Problems => write!(f, "Problems"),
            Self::Output => write!(f, "Output"),
        }
    }
}

/// The explorer on the left. On the right: two codes side by side, the terminal under them.
fn layout() -> UiDock<Tab> {
    let codes = UiDockNode::split_x(0.5, UiDockNode::tabs([Tab::File(0), Tab::File(1)]), UiDockNode::tab(Tab::File(2)));
    let right = UiDockNode::split_y(0.6, codes, UiDockNode::tabs([Tab::Terminal, Tab::Problems, Tab::Output]));
    UiDock::new(UiDockNode::split_x(0.18, UiDockNode::tabs([Tab::Explorer, Tab::Search]), right))
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: ide".to_string());
    let mut dock = layout();
    let mut codes: Vec<String> = FILES.iter().map(|(_, code)| code.to_string()).collect();
    let mut console = UiConsole::new().with_commands(["build", "run", "clear", "help"]);
    console.log("Ready. Type help.");
    let (mut query, mut src) = (String::new(), true);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut page = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);

        // A bar of menus. Built at each frame: the check of `View` changes.
        let native = dock.mode == UiWindowMode::Native;
        let view = [UiMenuItem::new("Reset the layout"), UiMenuItem::new("Native windows").with_checked(native)];
        match page.ui_menu_bar(&[("View", &view)]).map(|item| item.label) {
            Some("Reset the layout") => dock = layout().with_mode(dock.mode),
            Some("Native windows") => dock.mode = if native { UiWindowMode::Ui } else { UiWindowMode::Native },
            _ => {}
        }
        // A status bar at the bottom.
        {
            let (tabs, windows) = (dock.len(), dock.windows.len());
            let mut status = page.ui_bar(true);
            status.ui_add(UiText::caption(ui_format!("{tabs} tabs, {windows} windows. Drag a tab by its title.")));
        }

        // The dock, in the room left. A file opened by the explorer or the search: after drawing it.
        let mut opened = None;
        page.ui_dock(&mut dock, |ui, tab| match *tab {
            Tab::Explorer => {
                if let Some(mut folder) = ui.ui_collapsing("src", &mut src) {
                    for (file, (name, _)) in FILES.iter().enumerate().take(3) {
                        if folder.ui_button(*name).is_clicked() {
                            opened = Some(file);
                        }
                    }
                }
                for (file, (name, _)) in FILES.iter().enumerate().skip(3) {
                    if ui.ui_button(*name).is_clicked() {
                        opened = Some(file);
                    }
                }
            }
            Tab::Search => {
                UiTextInput::search().with_placeholder("Search in the files").show(ui, &mut query);
                if query.is_empty() {
                    return;
                }
                for (file, code) in codes.iter().enumerate() {
                    for (line, text) in code.lines().enumerate().filter(|(_, text)| str::contains(text, query.as_str())) {
                        if ui.ui_button(ui_format!("{}:{} {}", FILES[file].0, line + 1, text.trim())).is_clicked() {
                            opened = Some(file);
                        }
                    }
                }
            }
            Tab::File(file) => {
                UiTextInput::code(1).with_size(UiVec::ZERO).show(ui, &mut codes[file]);
            }
            Tab::Terminal => {
                if let Some(command) = console.show(ui, UiVec::ZERO) {
                    let reply = match command.as_str() {
                        "build" => "Compiling game v0.1.0. Finished in 1.2s.",
                        "run" => "Running target/debug/game.",
                        "clear" => {
                            console.lines.clear();
                            return;
                        }
                        "help" => "Commands: build, run, clear, help.",
                        _ => "Unknown command. Type help.",
                    };
                    console.log(format!("> {command}"));
                    console.log(reply);
                }
            }
            Tab::Problems => {
                ui.ui_add(UiText::caption("warning: unused variable `start` (level.rs:5)"));
                ui.ui_add(UiText::caption("warning: method `draw` is never used (player.rs:17)"));
            }
            Tab::Output => {
                ui.ui_add(UiText::caption("Indexing the project: 5 files."));
                ui.ui_add(UiText::caption("Ready."));
            }
        });
        // Shown if it is open, else opened next to the first code.
        if let Some(file) = opened
            && !dock.focus(&Tab::File(file))
        {
            dock.insert_after(Tab::File(file), &Tab::File(0));
        }
    }
}
