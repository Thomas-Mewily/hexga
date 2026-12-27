//! The dictionary of `hexga_ui`: every component, alive, with its name.
//!
//! - By default, all of them in a random order: scroll, try them, click a name to open its page.
//! - `Surprise me` opens one at random.
//! - To find one: type a part of its name or of what it does, choose a kind (a list, one of, a number...), or use the index on
//!   the left.
//! - The page of a component has its demo, the code of this demo, and the other components of its kind. The back button of the
//!   mouse (or `Alt + Left`) goes back.
//!
//! The demos are in `demos.rs`. Run with `cargo run -p hexga_ui --example components`
use hexga_engine::prelude::*;
use hexga_engine::random::RngDummy64;

mod demos;
use demos::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Order {
    Random,
    Kind,
    Name,
}
const ORDERS: &[(Order, &str)] = &[(Order::Random, "Random"), (Order::Kind, "By kind"), (Order::Name, "A to Z")];

const BACKGROUND: Color = Color::rgba(0.004, 0.005, 0.008, 1.);

/// What is shown.
struct Dictionary {
    search: String,
    /// Only the components of this kind.
    kind: Option<Kind>,
    order: Order,
    /// The page open: an index in [`COMPONENTS`]. `None`: all of them.
    page: Option<usize>,
    history: UiHistory<Option<usize>>,
    /// The code of the demo of the page.
    code: String,
    /// The components, in a random order.
    shuffled: Vec<usize>,
    rng: RngDummy64,
}
impl Dictionary {
    fn new() -> Self {
        let mut dictionary = Self {
            search: String::new(),
            kind: None,
            order: Order::Random,
            page: None,
            history: UiHistory::new(),
            code: String::new(),
            shuffled: (0..COMPONENTS.len()).collect(),
            rng: RngDummy64::from_seed(seed()),
        };
        dictionary.shuffle();
        dictionary
    }
    fn shuffle(&mut self) {
        for i in (1..self.shuffled.len()).rev() {
            let j = self.rng.random_inside(&(0..=i));
            self.shuffled.swap(i, j);
        }
    }
    fn is_shown(&self, index: usize) -> bool {
        let component = &COMPONENTS[index];
        self.kind.is_none_or(|kind| kind == component.kind) && component.matches(&self.search)
    }
    /// The components found, in the order chosen.
    fn found(&self) -> Vec<usize> {
        let mut found: Vec<usize> = match self.order {
            Order::Random => self.shuffled.clone(),
            // They are written by kind.
            Order::Kind | Order::Name => (0..COMPONENTS.len()).collect(),
        };
        found.retain(|index| self.is_shown(*index));
        if self.order == Order::Name {
            found.sort_by_key(|index| COMPONENTS[*index].name.to_lowercase());
        }
        found
    }
    /// Opens a page, and keeps the previous one in the history.
    fn open(&mut self, page: Option<usize>) {
        if page != self.page {
            self.history.visit(self.page);
            self.go(page);
        }
    }
    fn go(&mut self, page: Option<usize>) {
        self.page = page;
        self.code = page.map(|index| COMPONENTS[index].code()).unwrap_or_default();
    }
    fn open_random(&mut self, found: &[usize]) {
        let others: Vec<usize> = found.iter().copied().filter(|index| Some(*index) != self.page).collect();
        if !others.is_empty() {
            let index = self.rng.random_inside(&(0..others.len()));
            self.open(Some(others[index]));
        }
    }

    /// The search, the kinds, and the names of the components found.
    fn index(&mut self, ui: &mut Draw, kinds: &[(Option<Kind>, String)]) {
        ui.ui_title("Components");
        ui.ui_id("search");
        let searched = UiTextInput::search().with_placeholder("Name, or what it does").show(ui, &mut self.search).value.changed;
        let filtered = ui.ui_radios(&mut self.kind, kinds, UiChoiceLook::Combo).value;
        if searched || filtered {
            // What is found, and not the page of another one.
            self.open(None);
        }
        let mut page = self.page;
        {
            let mut names = ui.ui_scroll_area(UiVec::ZERO);
            for (kind, title) in Kind::ALL {
                let of_kind: Vec<_> = (0..COMPONENTS.len()).filter(|index| COMPONENTS[*index].kind == kind && self.is_shown(*index)).map(|index| (index, COMPONENTS[index].name)).collect();
                if !of_kind.is_empty() {
                    names.ui_id(title).ui_add(UiText::caption(title));
                    names.ui_id((title, "names")).ui_radios(&mut page, &of_kind, UiChoiceLook::List);
                }
            }
        }
        self.open(page);
    }

    /// All the components found, alive.
    fn gallery(&mut self, ui: &mut Draw, state: &mut State, found: &[usize]) {
        {
            let mut bar = ui.ui_bar(false);
            bar.ui_radios(&mut self.order, ORDERS, UiChoiceLook::Button);
        }
        if found.is_empty() {
            ui.ui_text("No component found.");
            if ui.ui_button("Show all of them").is_clicked() {
                self.search.clear();
                self.kind = None;
            }
            return;
        }
        // 3 cards in a row, or less in a narrow window.
        let area = ui.ui_remaining().size;
        let card = ui.ui_world(&UiFloat::viewport_min(0.36));
        let columns = (area.x / card).floor().clamp(1., 3.);
        let bar = ui.ui_style().scroll.bar;
        let bar = ui.ui_world(&bar);
        let size = UiVec::new(UiFloat::value((area.x - bar * 2.) / columns), UiFloat::viewport_min(0.297));
        let list = UiScrollList::new(found.iter().copied(), size).grid();
        let mut clicked = None;
        // From the top when something else is searched.
        ui.ui_id((&self.search, self.kind.map(Kind::name)));
        ui.ui_scroll_list(&list, |ui, _, index| {
            let component = &COMPONENTS[index];
            ui.ui_id(component.name);
            let mut card = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let rect = card.rect();
            card.ui_fill(&rect, BACKGROUND);
            if card.ui_button(component.name).is_clicked() {
                clicked = Some(index);
            }
            card.ui_add(UiText::caption(component.kind.name()));
            let mut demo = card.ui_container(UiVec::ZERO, UiSeparatorAxis::Y);
            (component.demo)(&mut demo, state);
        });
        if clicked.is_some() {
            self.open(clicked);
        }
    }

    /// The page of a component.
    fn page(&mut self, ui: &mut Draw, state: &mut State, index: usize, found: &[usize]) {
        let v = UiFloat::viewport_min;
        let component = &COMPONENTS[index];
        // In the order of the gallery.
        let place = found.iter().position(|other| *other == index);
        let mut to = None;
        {
            let mut bar = ui.ui_bar(false);
            let button = UiVec::new(v(0.14), UiFloat::ZERO);
            if bar.ui_set_next_size(button).ui_button("All").is_clicked() {
                to = Some(None);
            }
            for (name, step) in [("Previous", found.len().saturating_sub(1)), ("Next", 1)] {
                if bar.ui_set_next_size(button).ui_button(name).is_clicked() && !found.is_empty() {
                    to = Some(Some(found[place.map_or(0, |place| (place + step) % found.len())]));
                }
            }
        }
        ui.ui_title(component.name);
        ui.ui_text(component.about);
        ui.ui_add(UiText::caption(ui_format!("{}. More in the example `{}`.", component.kind.name(), component.example)));
        {
            ui.ui_id(component.name);
            let mut demo = ui.ui_group_box(UiVec::new(UiFloat::ZERO, v(0.42)), "Demo");
            (component.demo)(&mut demo, state);
        }
        // The others of its kind, at the bottom.
        {
            let others: Vec<(usize, &str)> = (0..COMPONENTS.len()).filter(|other| COMPONENTS[*other].kind == component.kind).map(|other| (other, COMPONENTS[other].name)).collect();
            let mut other = index;
            ui.ui_id("others").ui_at_end();
            let mut others_area = ui.ui_scroll_area(UiVec::new(UiFloat::ZERO, v(0.1)));
            if others_area.ui_radios(&mut other, &others, UiChoiceLook::Chip).value {
                to = Some(Some(other));
            }
        }
        ui.ui_id((component.name, "code")).ui_set_next_size(UiVec::ZERO);
        UiTextInput::code(8).with_read_only(true).show(ui, &mut self.code);
        if let Some(to) = to {
            self.open(to);
        }
    }
}

/// Another one each time it is run.
fn seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    return 0;
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos() as u64)
}

#[hexga_engine::main]
async fn main() {
    CurrentWindow.set_title("hexga_ui: components".to_string());
    // Smaller than by default, and it follows the size of the window.
    Draw.ui_style_mut(|style| {
        let v = UiFloat::viewport_min;
        style.text.title = v(0.035);
        style.text.body = v(0.025);
        style.text.caption = v(0.02);
        style.field.size.y = v(0.045);
        style.button.size.y = v(0.045);
        style.button.padding = UiVec::splat(v(0.006));
        style.list.item = v(0.034);
        style.margin = UiVec::splat(v(0.003));
        style.padding = v(0.008);
    });
    let mut dictionary = Dictionary::new();
    let mut state = State::new();
    let mut kinds = vec![(None, format!("All kinds ({})", COMPONENTS.len()))];
    kinds.extend(Kind::ALL.map(|(kind, name)| (Some(kind), format!("{name} ({})", COMPONENTS.iter().filter(|component| component.kind == kind).count()))));

    loop {
        AppLoop.next_frame().await;
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        let ui = &mut Draw;
        Draw.quad().rect(ui.ui_root()).color(BACKGROUND);
        if let Some(page) = dictionary.history.ui_navigate(ui, &dictionary.page) {
            dictionary.go(page);
        }

        let mut columns = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        {
            let mut left = columns.ui_panel(UiVec::new(UiFloat::viewport_min(0.45), UiFloat::ZERO), UiSeparatorAxis::Y);
            let found = dictionary.found();
            if left.ui_at_end().ui_button("Surprise me").is_clicked() {
                dictionary.open_random(&found);
            }
            left.ui_at_end().ui_add(UiText::caption(ui_format!("{} of {} components", found.len(), COMPONENTS.len())));
            dictionary.index(&mut left, &kinds);
        }
        {
            let mut right = columns.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
            let found = dictionary.found();
            match dictionary.page {
                Some(index) => dictionary.page(&mut right, &mut state, index, &found),
                None => dictionary.gallery(&mut right, &mut state, &found),
            }
        }
        drop(columns);

        // What a demo opened, over the rest.
        if let Some((source, over)) = state.over {
            let mut open = true;
            over(ui, &mut state, source, &mut open);
            if !open {
                state.over = None;
            }
        }
    }
}
