//! The debug menu of the engine, over a small scene: `F7` opens and closes it (or its button, in the corner).
//!
//! Its panels show the frames per second, the time of the last frames, the memory, what is drawn, the pages of the texture
//! packer, the loaded assets (sorted by a click on a column, opened by a double click), the shortcuts (click one to remap it:
//! saved in `config/shortcut.ron`), the wireframe, and the screenshots (`F12`, in `diagnostics/<launch>/screenshots`).
//! "Log" shows the last messages of the logs. A pinned panel stays once the menu is closed, and a detached one is in its own window.
//!
//! The window of the menu is resized by its edges and its corners, minimized and maximized with the buttons of its title bar, and the
//! list of the panels is resized by the bar on its right. Beside what is exported, two small buttons open its folder and copy its path.
//!
//! "UI design" edits the style of the ui: several files open in tabs, one of them used by the app. The default one is used each time
//! the app starts (`config/default_ui.ron`).
//!
//! Run with `cargo run -p hexga_engine --example debug_menu`
// The assets of textures have a long chain of types.
#![recursion_limit = "256"]
use hexga_engine::prelude::*;

fn app_param() -> AppParam {
    // Open at the start, even in release, with the frames per second pinned.
    let menu = DebugMenuParam::DEBUG
        .with_open(true)
        .with_panels(DebugPanel::Frame | DebugPanel::Timeline | DebugPanel::Assets)
        .with_pinned(DebugPanel::Frame.flags());
    AppParam::default().with_title("Hexga debug menu".to_owned()).with_debug_menu(menu)
}

#[hexga_engine::main(app_param)]
async fn main() {
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    // Loaded as assets: listed in the panel of the assets.
    let load = |name: &str| Asset::<Texture>::load(format!("experimental/hexga_engine/asset/{name}")).expect("failed to read the image");
    let sprites = [load("ferris"), load("guard"), load("rock")];
    let mut time: float = 0.;

    loop {
        let frame = AppLoop.next_frame().await;
        time += frame.dt.secs();
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        Draw.quad().rect(Draw.ui_root()).color(Color::rgba(0.012, 0.014, 0.022, 1.));

        // Circles going around, and sprites bouncing: something for the wireframe and the draw statistics.
        let center = vec2(5.5, 4.5);
        for i in 0..12 {
            let angle = Angle::FULL / 12. * i as float + Angle::FULL / 8. * time;
            let pos = center + angle.to_vec2(3.);
            Draw.circle().center(pos).radius(0.35 + 0.1 * (time * 2. + i as float).sin()).color(Color::rgba(0.02 + 0.08 * i as float, 0.15, 1. - 0.08 * i as float, 1.));
        }
        Draw.set_sampler(Sampler::NEAREST);
        for (i, sprite) in sprites.iter().enumerate() {
            let bounce = (time * 3. + i as float * 1.3).sin().abs() * 1.2;
            let rect = Rect2::new(center + vec2(-2.4 + i as float * 1.6, -0.8 + bounce), vec2(1.4, 1.4));
            Draw.quad().rect(rect).texture(&*sprite.value());
        }

        let ui = &mut Draw;
        ui.ui_set_next(UiRect::new(UiVec::new(UiFloat::value(0.3), UiFloat::value(0.2)), UiVec::new(UiFloat::value(7.), UiFloat::value(0.5))));
        ui.ui_add(UiText::caption("F7: the debug menu, F12: a screenshot"));
    }
}
