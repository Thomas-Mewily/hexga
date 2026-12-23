//! The containers of `hexga_ui`: tabs (radios drawn as tabs), a tree and an accordion (collapsing headers), group boxes, a
//! stepper and a breadcrumb, a splitter between an inventory (a list whose slots are dragged to swap them) and a list by
//! pages, a masonry, a carousel, a screen at 16:9 with a text over it (a stack), a toolbar, a status bar, and a side panel.
//!
//! - Drag a slot of the inventory on another one to swap them.
//! - Drag the bar of the splitter.
//! - `Panel` in the toolbar opens the side panel: `Escape` (or a click outside) hides it.
//!
//! Run with `cargo run -p hexga_ui --example containers`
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
    CurrentWindow.set_title("hexga_ui: containers".to_string());
    let m = UiFloat::monitor_min;
    let mut tab = 0;
    let mut scene = vec![
        Node::new("World", vec![
            Node::new("Player", vec![Node::new("Sword", vec![]), Node::new("Camera", vec![])]),
            Node::new("Enemies", vec![Node::new("Slime", vec![]), Node::new("Bat", vec![])]),
            Node::new("Light", vec![]),
        ]),
    ];
    let mut part = Some(0);
    let (mut music, mut effects, mut fullscreen, mut vsync) = (0.6, 0.8, false, true);
    let mut step = 1;
    let mut path = vec!["Home", "Games", "Hexga", "Saves"];
    let mut split = 0.55;
    let mut slots = ["Axe", "Bow", "", "Key", "", "Map", "Gem", "", "", "Hat", "", "Orb"];
    let mut page = 0;
    let mut slide = 0;
    let mut panel = false;
    let mut clicks = 0;

    let names = ["Ada", "Alan", "Barbara", "Claude", "Dennis", "Donald", "Edsger", "Grace", "John", "Ken", "Linus", "Margaret", "Niklaus", "Tim"];
    let heights = [0.08, 0.12, 0.06, 0.1, 0.07, 0.13, 0.09, 0.06, 0.11];
    let colors = [
        Color::rgba(0.25, 0.47, 0.85, 1.),
        Color::rgba(0.85, 0.35, 0.4, 1.),
        Color::rgba(0.3, 0.7, 0.45, 1.),
        Color::rgba(0.9, 0.7, 0.25, 1.),
        Color::rgba(0.6, 0.4, 0.85, 1.),
    ];

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        ui.ui_root().with_color(Color::rgba(0.004, 0.005, 0.008, 1.)).draw();
        {
            let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
            let column = UiVec::new(m(0.5), UiFloat::ZERO);

            // Tabs, a tree, an accordion, group boxes.
            {
                let mut left = columns.ui_panel(column, UiSeparatorAxis::Y);
                left.ui_title("Tabs");
                left.ui_radios(&mut tab, &[(0, "Tree"), (1, "Accordion"), (2, "Groups")], UiToggleLook::Tab);
                {
                    let mut content = left.ui_scroll_area(UiVec::new(UiFloat::ZERO, m(0.42)));
                    match tab {
                        0 => tree(&mut *content, &mut scene),
                        1 => {
                            let parts = [
                                ("What is it?", "An immediate ui: the elements are drawn again at each frame, from the state of the game."),
                                ("Is it fast?", "The text is laid out once, and only the visible elements of a long list are drawn."),
                                ("Can I change its look?", "The style holds the sizes and the colors, the theme draws the elements."),
                            ];
                            for (i, (title, text)) in parts.iter().enumerate() {
                                if let Some(mut answer) = content.ui_accordion(&mut part, i, *title) {
                                    answer.ui_add(UiText::caption(*text));
                                }
                            }
                        }
                        _ => {
                            {
                                let mut audio = content.ui_group_box(UiVec::new(UiFloat::ZERO, m(0.16)), "Audio");
                                audio.ui_property("Music").ui_slider(&mut music, 0., 1.);
                                audio.ui_property("Effects").ui_slider(&mut effects, 0., 1.);
                            }
                            let mut video = content.ui_group_box(UiVec::new(UiFloat::ZERO, m(0.16)), "Video");
                            video.ui_switch(&mut fullscreen, "Fullscreen");
                            video.ui_switch(&mut vsync, "Vertical sync");
                        }
                    }
                }
                left.ui_separator();
                left.ui_add(UiText::caption("A stepper: click a step done to go back"));
                let steps = ["Account", "Profile", "Theme", "Done"];
                if let Some(back) = left.ui_stepper(&steps, step).value {
                    step = back;
                }
                {
                    let mut row = left.ui_container(UiVec::new(UiFloat::ZERO, m(0.05)), UiSeparatorAxis::X);
                    if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Back").is_clicked() {
                        step = step.saturating_sub(1);
                    }
                    if row.ui_set_next_size(UiVec::new(m(0.12), UiFloat::ZERO)).ui_button("Next").is_clicked() {
                        step = Ord::min(step + 1, steps.len() - 1);
                    }
                }
                left.ui_add(UiText::caption("A breadcrumb: click a folder to go back to it"));
                if let Some(back) = left.ui_breadcrumb(&path).value {
                    path.truncate(back + 1);
                }
                if left.ui_button("Open a folder").is_clicked() {
                    path.push("Folder");
                }
            }

            // A splitter between two lists, and a masonry.
            {
                let mut middle = columns.ui_panel(column, UiSeparatorAxis::Y);
                middle.ui_title("Lists");
                let [first, second] = middle.ui_splitter(UiVec::new(UiFloat::ZERO, m(0.42)), UiSeparatorAxis::X, &mut split);
                {
                    let mut inventory = middle.ui_container_in(&first, UiSeparatorAxis::Y);
                    inventory.ui_add(UiText::caption("Drag a slot"));
                    let cell = UiVec::new(m(0.065), m(0.065));
                    let list = UiList::new(slots.iter().map(|item| UiButton::new(UiText::caption(*item)))).with_cells(cell).with_draggable(true);
                    if let Some((a, b)) = inventory.ui_add(list).value.swap {
                        slots.swap(a, b);
                    }
                }
                {
                    let mut people = middle.ui_container_in(&second, UiSeparatorAxis::Y);
                    people.ui_add(UiText::caption("By pages"));
                    let list = UiList::new(names.iter().map(|name| UiText::new(*name))).with_page(page, 6);
                    page = people.ui_add(list).value.page;
                }
                middle.ui_add(UiText::caption("A masonry: each element under the shortest column"));
                let mut wall = middle.ui_flow(UiVec::ZERO, UiFlow::masonry(3));
                for (i, height) in heights.iter().enumerate() {
                    let alloc = wall.ui_alloc(UiVec::new(UiFloat::ZERO, m(*height)));
                    wall.ui_fill(&alloc.rect, colors[i % colors.len()]);
                }
            }

            // A toolbar, a carousel, a screen, a status bar.
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            {
                let mut tools = right.ui_bar(false);
                let button = UiVec::new(m(0.12), UiFloat::ZERO);
                if tools.ui_set_next_size(button).ui_button("Panel").is_clicked() {
                    panel = !panel;
                }
                if tools.ui_set_next_size(button).ui_button("Click").is_clicked() {
                    clicks += 1;
                }
                let badge = tools.ui_set_next_size(button).ui_button("Inbox").rect;
                tools.ui_badge(badge, clicks);
            }
            {
                let mut status = right.ui_bar(true);
                status.ui_add(UiText::caption(ui_format!("Slide {} of 3", slide + 1)));
                status.ui_at_end().ui_add(UiText::caption(ui_format!("{clicks} clicks")));
            }
            right.ui_title("Carousel");
            {
                let mut pages = right.ui_carousel(UiVec::new(UiFloat::ZERO, m(0.2)), &mut slide, 3);
                let rect = pages.ui_remaining();
                pages.ui_fill(&rect, colors[slide].faded(0.35));
                pages.ui_align(UiAlign::CENTER);
                match slide {
                    0 => pages.ui_title("Swipe, or click an arrow"),
                    1 => pages.ui_title("A page"),
                    _ => pages.ui_title("The last page"),
                };
            }
            right.ui_add(UiText::caption("A screen at 16:9, a text over it"));
            let mut screen = right.ui_aspect_ratio(UiVec::new(UiFloat::ZERO, m(0.25)), 16. / 9., UiAlign::CENTER);
            let mut layers = screen.ui_flow(UiVec::ZERO, UiFlow::Stack);
            let rect = layers.ui_alloc(UiVec::ZERO).rect;
            layers.ui_fill(&rect, Color::rgba(0.08, 0.1, 0.16, 1.));
            layers.ui_align(UiAlign::CENTER).ui_title("Game over");
            layers.ui_align(UiAlign::BOTTOM).ui_add(UiText::caption("Press a key"));
        }

        // Over the rest: drawn last.
        if let Some(mut side) = ui.ui_side_panel(UiSide::Right, m(0.4), &mut panel) {
            side.ui_title("Side panel");
            side.ui_add(UiText::caption("It slides in from the side. Escape hides it."));
            side.ui_property("Music").ui_slider(&mut music, 0., 1.);
            side.ui_property("Effects").ui_slider(&mut effects, 0., 1.);
        }
    }
}
