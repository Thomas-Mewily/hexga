//! An inspector made from the types in `hexga_ui` (with [`UiInspect`] implemented for a struct of the game), and a console
//! whose commands change what is inspected.
//!
//! - Open a header to change its fields.
//! - Type `help` in the console, then `spawn` (a new enemy) or `god`.
//!
//! Run with `cargo run -p hexga_ui --example inspector`
use hexga_engine::prelude::*;

struct Enemy {
    name: String,
    life: i32,
    speed: f32,
    color: Color,
    pos: Vec2,
    boss: bool,
    /// Not shown: the state of its header in the inspector.
    open: bool,
}
impl Enemy {
    fn new(name: &str, life: i32, color: Color, boss: bool) -> Self {
        Self { name: name.to_string(), life, speed: 1.5, color, pos: Vec2::ZERO, boss, open: false }
    }
}
/// Its fields, in a header with its name (the name given is its index in a list).
impl UiInspect for Enemy {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, _name: &str) -> bool {
        let Some(mut fields) = ui.ui_collapsing(self.name.as_str(), &mut self.open) else { return false };
        let fields = &mut *fields;
        self.name.ui_inspect(fields, "Name") | self.life.ui_inspect(fields, "Life") | self.speed.ui_inspect(fields, "Speed")
            | self.color.ui_inspect(fields, "Color") | self.pos.ui_inspect(fields, "Position") | self.boss.ui_inspect(fields, "Boss")
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: inspector".to_string());
    let m = UiFloat::monitor_min;
    let mut boss = Enemy::new("Dragon", 300, Color::rgba(0.85, 0.3, 0.2, 1.), true);
    boss.open = true;
    let mut enemies = vec![Enemy::new("Slime", 10, Color::rgba(0.4, 0.8, 0.4, 1.), false), Enemy::new("Bat", 6, Color::rgba(0.5, 0.4, 0.7, 1.), false)];
    let mut gravity: f32 = 9.8;
    let mut god = false;
    let mut console = UiConsole::new().with_commands(["help", "clear", "spawn", "god", "gravity"]);
    console.log("Ready. Type help.");

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // An inspector.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.85), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Inspector");
            let mut fields = left.ui_scroll_area(UiVec::ZERO);
            fields.ui_inspect(&mut gravity, "Gravity");
            fields.ui_inspect(&mut god, "God mode");
            fields.ui_inspect(&mut boss, "Boss");
            // A list: a header, then each enemy.
            fields.ui_inspect(&mut enemies, "Enemies");
        }

        // A console.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Console");
        if let Some(command) = console.show(&mut *right, UiVec::ZERO) {
            let reply = match command.split_whitespace().next().unwrap_or_default() {
                "help" => "Commands: help, clear, spawn, god, gravity".to_string(),
                "clear" => {
                    console.lines.clear();
                    String::new()
                }
                "spawn" => {
                    enemies.push(Enemy::new("Ghost", 20, Color::rgba(0.8, 0.8, 0.9, 1.), false));
                    format!("{} enemies", enemies.len())
                }
                "god" => {
                    god = !god;
                    format!("God mode: {god}")
                }
                "gravity" => format!("Gravity: {gravity}"),
                other => format!("Unknown command: {other}"),
            };
            if !reply.is_empty() {
                console.log(reply);
            }
        }
    }
}
