//! A tree in `hexga_ui`: headers that open and close, in headers, moved to the right.
//!
//! - Click a header (or focus it with `Tab` and press `Enter`) to open or close it.
//!
//! Run with `cargo run -p hexga_ui --example collapsing`
use hexga_engine::prelude::*;

/// A node of the tree.
struct Node {
    name: &'static str,
    open: bool,
    children: Vec<Node>,
}
impl Node {
    fn new(name: &'static str, children: Vec<Node>) -> Self {
        Self { name, open: true, children }
    }
}

/// The nodes and their children, each one a collapsing header moved to the right.
fn tree<D: UiDrawer>(ui: &mut D, nodes: &mut [Node]) {
    for node in nodes {
        let leaf = node.children.is_empty();
        if let Some(mut children) = UiCollapsing::new(UiText::new(node.name)).with_leaf(leaf).show(ui, &mut node.open) {
            tree(&mut *children, &mut node.children);
        }
    }
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: collapsing".to_string());
    let mut scene = vec![
        Node::new("World", vec![
            Node::new("Player", vec![Node::new("Sword", vec![]), Node::new("Camera", vec![])]),
            Node::new("Enemies", vec![Node::new("Slime", vec![]), Node::new("Bat", vec![])]),
            Node::new("Light", vec![]),
        ]),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(Color::rgba(0.004, 0.005, 0.008, 1.));
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Tree");
        let mut content = panel.ui_scroll_area(UiVec::ZERO);
        tree(&mut *content, &mut scene);
    }
}
