//! The headers that open and close in `hexga_ui`: a tree (headers in headers, moved to the right), and an accordion (one part
//! open at a time).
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
    let m = UiFloat::monitor_min;
    let mut scene = vec![
        Node::new("World", vec![
            Node::new("Player", vec![Node::new("Sword", vec![]), Node::new("Camera", vec![])]),
            Node::new("Enemies", vec![Node::new("Slime", vec![]), Node::new("Bat", vec![])]),
            Node::new("Light", vec![]),
        ]),
    ];
    // A text doesn't wrap: a line of it is a line on the screen.
    let parts = [
        ("What is it?", "An immediate ui: the elements are drawn\nagain at each frame, from the game state."),
        ("Is it fast?", "The text is laid out once, and only the\nvisible elements of a long list are drawn."),
        ("Can I change its look?", "The style holds the sizes and the colors,\nthe theme draws the elements."),
    ];
    let mut part = Some(0);

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);

        // A tree.
        {
            let mut left = columns.ui_panel(UiVec::new(m(0.8), UiFloat::ZERO), UiSeparatorAxis::Y);
            left.ui_title("Tree");
            let mut content = left.ui_scroll_area(UiVec::ZERO);
            tree(&mut *content, &mut scene);
        }

        // An accordion.
        let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        right.ui_title("Accordion");
        for (i, (title, text)) in parts.iter().enumerate() {
            if let Some(mut answer) = right.ui_accordion(&mut part, i, *title) {
                answer.ui_add(UiText::caption(*text));
            }
        }
    }
}
