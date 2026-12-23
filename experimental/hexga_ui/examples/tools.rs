//! The elements of the tools and the editors of `hexga_ui`: an inspector made from the types (with [`UiInspect`] implemented
//! for a struct of the game), a console with commands, a viewport with a camera, a node graph, a curve, a gradient and a
//! timeline.
//!
//! - Drag the viewport to move its camera, the wheel zooms at the cursor.
//! - Drag a node by its title, drag a wire from an output to an input.
//! - Double click a curve, a gradient or a track to add a point, a stop or a key; a click with the right button removes it.
//! - Type `help` in the console.
//!
//! Run with `cargo run -p hexga_ui --example tools`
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
/// Its fields, in a header that opens.
impl UiInspect for Enemy {
    fn ui_inspect<D: UiDrawer>(&mut self, ui: &mut D, name: &str) -> bool {
        let Some(mut fields) = ui.ui_collapsing(name, &mut self.open) else { return false };
        let fields = &mut *fields;
        self.name.ui_inspect(fields, "Name") | self.life.ui_inspect(fields, "Life") | self.speed.ui_inspect(fields, "Speed")
            | self.color.ui_inspect(fields, "Color") | self.pos.ui_inspect(fields, "Position") | self.boss.ui_inspect(fields, "Boss")
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: tools".to_string());
    let m = UiFloat::monitor_min;
    let mut enemies = vec![
        Enemy::new("Slime", 10, Color::rgba(0.4, 0.8, 0.4, 1.), false),
        Enemy::new("Bat", 6, Color::rgba(0.5, 0.4, 0.7, 1.), false),
        Enemy::new("Dragon", 300, Color::rgba(0.85, 0.3, 0.2, 1.), true),
    ];
    enemies[0].open = true;
    let mut gravity: f32 = 9.8;
    let mut console = UiConsole::new().with_commands(["help", "clear", "spawn", "god", "gravity"]);
    console.log("Ready. Type help.");
    let mut god = false;
    // Set at the first frame, from the size of the screen.
    let mut camera = None;
    let mut nodes = Vec::new();
    let mut links = vec![UiLink { from: (0, 0), to: (2, 0) }, UiLink { from: (1, 0), to: (2, 1) }];
    let mut curve = vec![vec2(0., 0.), vec2(0.3, 0.6), vec2(1., 1.)];
    let mut stops = vec![(0., Color::rgba(0.1, 0.2, 0.6, 1.)), (0.5, Color::rgba(0.9, 0.4, 0.3, 1.)), (1., Color::rgba(1., 0.9, 0.5, 1.))];
    let mut time = 1.;
    let mut tracks = vec![UiTrack::new("Position", [0., 1., 2.5]), UiTrack::new("Rotation", [0.5, 2.]), UiTrack::new("Color", [1.5, 3.5])];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let unit = ui.ui_root().size.y;
        let camera = camera.get_or_insert(UiCamera { pos: Vec2::ZERO, zoom: unit / 12. });
        if nodes.is_empty() {
            let at = |x: float, y: float| vec2(x, y) * unit;
            nodes = vec![
                UiNode::new("Time", at(0.02, 0.02)).with_outputs(["Seconds"]),
                UiNode::new("Color", at(0.02, 0.15)).with_outputs(["Rgba"]),
                UiNode::new("Mix", at(0.3, 0.06)).with_inputs(["Amount", "Color"]).with_outputs(["Result"]),
            ];
        }
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let column = UiVec::new(m(0.5), UiFloat::ZERO);

        // An inspector, a console.
        {
            let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
            left.ui_title("Inspector");
            {
                let mut fields = left.ui_scroll_area(UiVec::new(UiFloat::ZERO, m(0.45)));
                fields.ui_inspect(&mut gravity, "Gravity");
                fields.ui_inspect(&mut god, "God mode");
                fields.ui_inspect(&mut enemies, "Enemies");
            }
            left.ui_title("Console");
            if let Some(command) = console.show(&mut *left, UiVec::ZERO) {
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

        // A viewport, a node graph.
        {
            let mut middle = columns.ui_panel(column, UiSeparatorAxis::Y);
            middle.ui_title("Viewport");
            {
                let mut world = middle.ui_viewport(UiVec::new(UiFloat::ZERO, m(0.35)), camera);
                for x in -8..8 {
                    for y in -8..8 {
                        let color = if (x + y) % 2 == 0 { Color::rgba(0.12, 0.16, 0.22, 1.) } else { Color::rgba(0.16, 0.2, 0.28, 1.) };
                        world.ui_fill(&Rect2::new(vec2(x as float, y as float), Vec2::ONE), color);
                    }
                }
                for (i, enemy) in enemies.iter().enumerate() {
                    let pos = enemy.pos + vec2(i as float * 2. - 2., 0.);
                    world.ui_fill(&Rect2::new(pos, Vec2::splat(0.8)), enemy.color);
                }
            }
            middle.ui_add(UiText::caption(ui_format!("Camera {:.1}, {:.1}, zoom {:.1}", camera.pos.x, camera.pos.y, camera.zoom)));
            middle.ui_title("Node graph");
            if let Some(node) = UiNodeGraph::new().show(&mut *middle, &mut nodes, &mut links).value.clicked {
                middle.ui_toast(ui_format!("{}", nodes[node].title));
            }
        }

        // A curve, a gradient, a timeline.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Curve");
        {
            let mut row = right.ui_container(UiVec::new(UiFloat::ZERO, m(0.22)), UiSeparatorAxis::X);
            UiCurveEditor::new().with_preview(|x| x * x).with_size(UiVec::new(m(0.22), m(0.2))).show(&mut *row, &mut curve);
            row.ui_add(UiText::caption(ui_format!("y at 0.5: {:.2}", UiCurveEditor::sample(&curve, 0.5, true))));
        }
        right.ui_title("Gradient");
        UiGradientEditor::new().show(&mut *right, &mut stops);
        right.ui_title("Timeline");
        UiTimeline::new(4.).show(&mut *right, &mut time, &mut tracks);
        right.ui_add(UiText::caption(ui_format!("Time {time:.2}s")));
    }
}
