//! An artist-editable menu: code uses semantic names; files own the presentation.
//!
//! Edit themes and named layouts on the left, or open F7 / Interface design / UI design.
//! Every valid change previews immediately. Save, Reload, Undo, Export and Backups
//! are available in either editor. Shared themes live in separate reusable files.
//! Several files can be open in tabs: "In use" chooses the one of the app.
//!
//! Run with `cargo run -p hexga_ui --example ui_design`.
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("examples/data_driven/design", "experimental/hexga_ui/examples/data_driven/design");
    CurrentWindow.set_title("UI design | live themes and named layouts | F7: debug tools".to_string());
    UiDesign
        .load("experimental/hexga_ui/examples/data_driven/design/layouts.ron")
        .expect("load UI design");
    let mut retries = 0;
    let mut options = false;
    let (mut difficulty, mut volume) = (1, 0.6);
    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(Draw.ui_root()).color(rgb(0.012, 0.02, 0.035));
        let mut draw = Draw;
        // The editing tools keep a stable style while the preview changes.
        let mut editor_style = draw.ui_scope_style(UiStyle::DEFAULT.scaled(0.55));
        let mut columns = editor_style.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let width = columns.rect().size.x * 0.48;
            let mut editor = columns.ui_panel(UiVec::new(UiFloat::value(width), UiFloat::ZERO), UiSeparatorAxis::Y);
            let mut editor = editor.ui_scroll_area(UiVec::ZERO);
            editor.ui_title("Live UI design");
            UiDesign.editor(&mut editor);
        }
        columns.ui_design(|ui| {
            ui.ui_named_panel("menu", |ui| {
                ui.ui_named_text("heading");
                // No colors, shape, size, icon or label hardcoded in application logic.
                if ui.ui_named_button("game_over").is_clicked() {
                    retries += 1;
                }
                if ui.ui_named_button("options").is_clicked() {
                    options = !options;
                }
                // Only what to draw: tabs or radios, a knob or a slider... is in the catalog ("Named widget" / "Look").
                ui.ui_named("difficulty").ui_choice(&mut difficulty, &[(0, "Easy"), (1, "Normal"), (2, "Hard")]);
                ui.ui_named("volume").ui_number(&mut volume, 0.0..=1.);
                ui.ui_named_text_value("status", ui_format!("Retries: {retries} | Options: {options}"));
                ui.ui_named_panel("best_players", |ui| {
                    ui.ui_named_text("scores_title");
                    for (id, player, score) in [(0, "Ferris", 9600), (1, "Moss", 8400), (2, "Amber", 7200)] {
                        // Stable per-row parent IDs; the row styling is shared.
                        let height = ui.ui_style().text.body + ui.ui_style().margin.y * 2.;
                        let mut row = ui.ui_id(id).ui_container(UiVec::new(UiFloat::ZERO, height), UiSeparatorAxis::X);
                        row.ui_named_text_value("score_row", ui_format!("{player}    {score}"));
                    }
                });
            });
        });
    }
}
