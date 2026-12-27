//! Any value that serde serializes, inspected and edited without implementing anything: `#[derive(Serialize, Deserialize)]` is
//! enough. Both sides edit the same player, the line on the top shows it.
//!
//! - On the left, [`UiSerdeInspector`] (`ui.ui_serde`): its fields in a tree, each one with its editor. Type the name of
//!   another class (`mage`), or a level too big: the edit isn't applied, a toast says why.
//! - On the right, [`UiSerdeEditor`]: click a part in the tree (the weapon, an item of the inventory, the whole player) to see
//!   its RON or its JSON, and edit it. Each edit that deserializes changes the player: write `None` as the weapon, or
//!   `bow(3, 1.5)`. While the text doesn't deserialize, its error is shown in red.
//!
//! Run with `cargo run -p hexga_ui --example serde_inspector`
use hexga_engine::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Class {
    Warrior,
    Mage,
    Rogue,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Weapon {
    Fists,
    Sword { damage: u32, enchanted: bool },
    /// Its arrows, and its range.
    Bow(u32, f32),
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Stats {
    strength: u8,
    agility: u8,
    wisdom: u8,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Player {
    name: String,
    level: u8,
    life: f32,
    alive: bool,
    class: Class,
    position: (f32, f32),
    weapon: Option<Weapon>,
    stats: Stats,
    inventory: Vec<String>,
    quests: BTreeMap<String, bool>,
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: serde inspector".to_string());
    let m = UiFloat::monitor_min;
    let mut player = Player {
        name: "Ferris".to_string(),
        level: 3,
        life: 75.,
        alive: true,
        class: Class::Warrior,
        position: (12.5, -4.),
        weapon: Some(Weapon::Sword { damage: 12, enchanted: false }),
        stats: Stats { strength: 14, agility: 9, wisdom: 6 },
        inventory: vec!["Potion".to_string(), "Rope".to_string(), "Old key".to_string()],
        quests: BTreeMap::from([("Find the key".to_string(), true), ("Open the door".to_string(), false)]),
    };
    let mut editor = UiSerdeEditor::new().with_tree_lines(9).with_lines(9);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));

        // The player, as the game sees it.
        let weapon = match &player.weapon {
            None => "nothing".to_string(),
            Some(Weapon::Fists) => "fists".to_string(),
            Some(Weapon::Sword { damage, enchanted }) => format!("a sword ({damage} damage{})", if *enchanted { ", enchanted" } else { "" }),
            Some(Weapon::Bow(arrows, range)) => format!("a bow ({arrows} arrows, range {range})"),
        };
        ui.ui_title(ui_format!(
            "{} the {:?}, level {}: {} life, {} items, holds {weapon}",
            player.name, player.class, player.level, player.life, player.inventory.len()
        ));

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.8), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_text("Its fields (UiSerdeInspector)");
            let mut fields = left.ui_scroll_area(UiVec::ZERO);
            fields.ui_serde(&mut player, "Player");
        }
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_text("A part as a text (UiSerdeEditor)");
        editor.show(&mut *right, &mut player);
    }
}
