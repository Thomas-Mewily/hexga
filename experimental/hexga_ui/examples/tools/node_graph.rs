//! A node graph in `hexga_ui`: nodes with inputs and outputs, and the wires between them.
//!
//! - Drag a node by its title.
//! - Drag a wire from an output to an input.
//!
//! Run with `cargo run -p hexga_ui --example node_graph`
use hexga_engine::prelude::*;

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: node graph".to_string());
    // Set at the first frame, from the size of the screen.
    let mut nodes = Vec::new();
    // From (node, output) to (node, input).
    let mut links = vec![UiLink { from: (0, 0), to: (2, 0) }, UiLink { from: (1, 0), to: (2, 1) }, UiLink { from: (2, 0), to: (3, 0) }];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        if nodes.is_empty() {
            let unit = ui.ui_root().size.y;
            let at = |x: float, y: float| vec2(x, y) * unit;
            nodes = vec![
                UiNode::new("Time", at(0.1, 0.1)).with_outputs(["Seconds"]),
                UiNode::new("Color", at(0.1, 0.45)).with_outputs(["Rgba"]),
                UiNode::new("Mix", at(0.65, 0.25)).with_inputs(["Amount", "Color"]).with_outputs(["Result"]),
                UiNode::new("Screen", at(1.25, 0.3)).with_inputs(["Color"]),
            ];
        }

        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Node graph");
        panel.ui_add(UiText::caption(ui_format!("{} nodes, {} wires", nodes.len(), links.len())));
        if let Some(node) = UiNodeGraph::new().show(&mut *panel, &mut nodes, &mut links).value.clicked {
            panel.ui_toast(ui_format!("{}", nodes[node].title));
        }
    }
}
