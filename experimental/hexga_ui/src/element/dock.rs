//! A dock: parts of the ui (its tabs) in splits that are resized, moved by their tab, and detached in windows. The layout of
//! an IDE: a file explorer, two codes side by side, a terminal under them.
use super::*;

/// The tabs of a [`UiDock`] in splits: a binary tree. Its leaves are tabs on top of each other (one is shown), its other nodes
/// are two nodes side by side with a bar between them, dragged to resize them.
///
/// ```ignore
/// // A file explorer on the left. On the right: two codes side by side, the terminal under them.
/// let codes = UiDockNode::split_x(0.5, UiDockNode::tab(Tab::Code(0)), UiDockNode::tab(Tab::Code(1)));
/// let right = UiDockNode::split_y(0.7, codes, UiDockNode::tab(Tab::Terminal));
/// let root = UiDockNode::split_x(0.2, UiDockNode::tab(Tab::Explorer), right);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum UiDockNode<T> {
    /// Tabs on top of each other: the `active` one is shown, under the bar of their titles.
    Tabs { tabs: Vec<T>, active: usize },
    /// Two nodes side by side along `axis` (along `y`, the first one is at the top), with a bar between them that resizes them:
    /// the first one takes `part` of the room, from `0` to `1`.
    Split { axis: UiAxis, part: float, nodes: Box<[UiDockNode<T>; 2]> },
}
impl<T> Default for UiDockNode<T> {
    /// No tab.
    fn default() -> Self {
        Self::Tabs { tabs: Vec::new(), active: 0 }
    }
}
impl<T> UiDockNode<T> {
    /// A leaf of one tab.
    pub fn tab(tab: T) -> Self {
        Self::Tabs { tabs: vec![tab], active: 0 }
    }
    /// A leaf of these tabs: the first one is shown.
    pub fn tabs(tabs: impl IntoIterator<Item = T>) -> Self {
        Self::Tabs { tabs: tabs.into_iter().collect(), active: 0 }
    }
    /// `first` and `second` side by side along `axis`: `first` takes `part` of the room (from `0` to `1`).
    pub fn split(axis: UiAxis, part: float, first: Self, second: Self) -> Self {
        Self::Split { axis, part, nodes: Box::new([first, second]) }
    }
    /// `left` takes `part` of the width, `right` the rest.
    pub fn split_x(part: float, left: Self, right: Self) -> Self {
        Self::split(UiAxis::X, part, left, right)
    }
    /// `top` takes `part` of the height, `bottom` the rest.
    pub fn split_y(part: float, top: Self, bottom: Self) -> Self {
        Self::split(UiAxis::Y, part, top, bottom)
    }

    /// No tab in it, and in its nodes.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Tabs { tabs, .. } => tabs.is_empty(),
            Self::Split { nodes, .. } => nodes.iter().all(Self::is_empty),
        }
    }
    /// The number of tabs in it, and in its nodes.
    pub fn len(&self) -> usize {
        match self {
            Self::Tabs { tabs, .. } => tabs.len(),
            Self::Split { nodes, .. } => nodes.iter().map(Self::len).sum(),
        }
    }
    /// The tab shown by its first leaf.
    pub fn active_tab(&self) -> Option<&T> {
        match self {
            Self::Tabs { tabs, active } => tabs.get(*active).or(tabs.last()),
            Self::Split { nodes, .. } => nodes[0].active_tab().or(nodes[1].active_tab()),
        }
    }

    fn for_each_mut(&mut self, f: &mut impl FnMut(&mut T)) {
        match self {
            Self::Tabs { tabs, .. } => tabs.iter_mut().for_each(f),
            Self::Split { nodes, .. } => nodes.iter_mut().for_each(|node| node.for_each_mut(f)),
        }
    }

    /// The number of leaves in it.
    fn leaves(&self) -> usize {
        match self {
            Self::Tabs { .. } => 1,
            Self::Split { nodes, .. } => nodes.iter().map(Self::leaves).sum(),
        }
    }
    /// Its leaf of this index (the leaves of its first node, then the ones of its second node): `index` goes down by the leaves
    /// before it.
    fn leaf_mut(&mut self, index: &mut usize) -> Option<&mut Self> {
        if let Self::Split { nodes, .. } = self {
            let [first, second] = &mut **nodes;
            return first.leaf_mut(index).or_else(|| second.leaf_mut(index));
        }
        if *index == 0 {
            return Some(self);
        }
        *index -= 1;
        None
    }
    /// The tabs of its first leaf.
    fn first_tabs_mut(&mut self) -> (&mut Vec<T>, &mut usize) {
        match self {
            Self::Tabs { tabs, active } => (tabs, active),
            Self::Split { nodes, .. } => nodes[0].first_tabs_mut(),
        }
    }
    /// Takes its tab of this index (in the order of the leaves): `index` goes down by the tabs before it.
    fn take(&mut self, index: &mut usize) -> Option<T> {
        match self {
            Self::Tabs { tabs, active } => {
                if *index >= tabs.len() {
                    *index -= tabs.len();
                    return None;
                }
                let tab = tabs.remove(*index);
                // The shown one stays shown, or the next one is.
                if *index < *active {
                    *active -= 1;
                }
                Some(tab)
            }
            Self::Split { nodes, .. } => {
                let [first, second] = &mut **nodes;
                first.take(index).or_else(|| second.take(index))
            }
        }
    }
    /// Puts `tab` in this leaf: at `place`.
    fn insert(&mut self, tab: T, place: UiDockPlace) {
        match place {
            UiDockPlace::Tab(index) => {
                let (tabs, active) = self.first_tabs_mut();
                let index = Ord::min(index, tabs.len());
                tabs.insert(index, tab);
                *active = index;
            }
            // A new leaf on this side of it.
            UiDockPlace::Side(side) => {
                let old = std::mem::take(self);
                let new = Self::tab(tab);
                *self = match side {
                    UiSide::Left => Self::split_x(0.5, new, old),
                    UiSide::Right => Self::split_x(0.5, old, new),
                    UiSide::Top => Self::split_y(0.5, new, old),
                    UiSide::Bottom => Self::split_y(0.5, old, new),
                };
            }
        }
    }
    /// Moves all its tabs at the end of `tabs`.
    fn move_into(self, tabs: &mut Vec<T>) {
        match self {
            Self::Tabs { tabs: own, .. } => tabs.extend(own),
            Self::Split { nodes, .. } => {
                let [first, second] = *nodes;
                first.move_into(tabs);
                second.move_into(tabs);
            }
        }
    }
    /// Removes its empty leaves: a split with an empty side becomes its other side.
    fn clean(&mut self) {
        match self {
            Self::Tabs { tabs, active } => *active = Ord::min(*active, tabs.len().saturating_sub(1)),
            Self::Split { nodes, .. } => {
                nodes[0].clean();
                nodes[1].clean();
                if nodes.iter().any(Self::is_empty)
                    && let Self::Split { nodes, .. } = std::mem::take(self)
                {
                    let [first, second] = *nodes;
                    *self = if first.is_empty() { second } else { first };
                }
            }
        }
    }
}
impl<T: PartialEq> UiDockNode<T> {
    /// It has `tab`, or one of its nodes has it.
    pub fn contains(&self, tab: &T) -> bool {
        match self {
            Self::Tabs { tabs, .. } => tabs.iter().any(|other| other == tab),
            Self::Split { nodes, .. } => nodes.iter().any(|node| node.contains(tab)),
        }
    }
    /// The tabs of its leaf with `tab`, the shown one, and the index of `tab` in them.
    fn find_mut(&mut self, tab: &T) -> Option<(&mut Vec<T>, &mut usize, usize)> {
        match self {
            Self::Tabs { tabs, active } => {
                let index = tabs.iter().position(|other| other == tab)?;
                Some((tabs, active, index))
            }
            Self::Split { nodes, .. } => {
                let [first, second] = &mut **nodes;
                first.find_mut(tab).or_else(|| second.find_mut(tab))
            }
        }
    }
}

/// A tab of a [`UiDock`] detached in a window: dragged out of its leaf, or chosen in its menu. Its close button docks its tabs
/// back.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiDockWindow<T> {
    /// Unique in its dock: the window keeps its place.
    pub id: u64,
    /// Its tabs: tabs can be dropped in it, it can be split too.
    pub node: UiDockNode<T>,
    pub size: UiVec,
    /// The docked leaf its tabs go back in (when it is closed, or with a double click): its index among the docked leaves, the
    /// one it was detached from. The last one if there are fewer.
    pub home: usize,
    /// Where its title bar is put the next time it is drawn (a pixel, `y` going down): under the cursor, when it is detached.
    /// `None`: where it was moved.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub at: Option<Vec2>,
}

/// Where a tab goes in a leaf of a [`UiDock`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiDockPlace {
    /// Among its tabs, at this index (the last one if too big).
    Tab(usize),
    /// In a new leaf on this side of it: the leaf is split.
    Side(UiSide),
}
impl UiDockPlace {
    /// The cross in the middle of `rect` (a leaf, in the world), of squares of `side`: in its middle a new tab, around it a new
    /// leaf on this side. Each place, and its square.
    fn cross(rect: Rect2, side: float, y_up: bool) -> [(Self, Rect2); 5] {
        // Smaller in a small leaf: the cross is in it.
        let side = side.min(rect.size.x.min(rect.size.y) / 3.5);
        let step = side * 1.15;
        let center = rect.center();
        let up = if y_up { step } else { -step };
        let square = |offset: Vec2| Rect2::new_centered(center + offset, Vec2::splat(side));
        [
            (Self::Tab(usize::MAX), square(Vec2::ZERO)),
            (Self::Side(UiSide::Left), square(vec2(-step, 0.))),
            (Self::Side(UiSide::Right), square(vec2(step, 0.))),
            (Self::Side(UiSide::Top), square(vec2(0., up))),
            (Self::Side(UiSide::Bottom), square(vec2(0., -up))),
        ]
    }
    /// What it covers in `rect` (a leaf, in the world): a half of it for a new leaf, all of it for a new tab.
    fn preview(self, rect: Rect2, y_up: bool) -> Rect2 {
        let half = rect.size / 2.;
        match self {
            Self::Tab(_) => rect,
            Self::Side(UiSide::Left) => Rect2::new(rect.pos, vec2(half.x, rect.size.y)),
            Self::Side(UiSide::Right) => Rect2::new(vec2(rect.pos.x + half.x, rect.pos.y), vec2(half.x, rect.size.y)),
            Self::Side(UiSide::Top) if y_up => Rect2::new(vec2(rect.pos.x, rect.pos.y + half.y), vec2(rect.size.x, half.y)),
            Self::Side(UiSide::Bottom) if !y_up => Rect2::new(vec2(rect.pos.x, rect.pos.y + half.y), vec2(rect.size.x, half.y)),
            Self::Side(_) => Rect2::new(rect.pos, vec2(rect.size.x, half.y)),
        }
    }
}

/// What a [`UiDock`] does after it is drawn: its tabs can't move while they are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum UiDockAction {
    /// The tab of index `tab` (from `from`: its leaf and its index in it) goes in the leaf `leaf`, at `place`.
    Move { tab: usize, from: (usize, usize), leaf: usize, place: UiDockPlace },
    /// The tab of index `tab` goes in a new window of `size` (in the world), its title bar at `at` (a pixel). Its tabs go back in
    /// the docked leaf `home`.
    Detach { tab: usize, at: Vec2, size: Vec2, home: usize },
    /// The tabs of this window go back in the dock.
    Close { window: usize },
}

/// The dragged tab of a [`UiDock`], found while it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiDockSource {
    /// Its leaf, and its index in it.
    leaf: usize,
    index: usize,
    /// The rectangle of its leaf, in the world: the size of its window if it is detached.
    rect: Rect2,
    /// The docked leaf it goes back in, if it is detached: its leaf, or the home of its window.
    home: usize,
}

/// The leaf under the dragged tab of a [`UiDock`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiDockTarget {
    leaf: usize,
    /// The leaf, in the world, and its scissor.
    rect: Rect2,
    clip: Rect2i,
    /// Over the titles: before or after one of them (and the line drawn there), or after the last one. `None`: from the square of
    /// its cross under the cursor ([`UiDockPlace::cross`]), if any.
    place: Option<(UiDockPlace, Rect2)>,
}

/// What a [`UiDock`] finds while it is drawn.
struct UiDockFrame {
    /// The id of the dock.
    id: UiID,
    /// The index of the next leaf, and of the next tab.
    leaf: usize,
    tab: usize,
    /// What is dragged, if it moved: maybe a tab of this dock.
    drag: Option<UiDrag>,
    source: Option<UiDockSource>,
    target: Option<UiDockTarget>,
    /// In a window: the menu of a tab docks it back (in the docked leaf `home`), instead of detaching it.
    in_window: bool,
    /// There is no docked part: see [`UiDock::show_windows`].
    floating: bool,
    home: usize,
    action: Option<UiDockAction>,
}

/// The menu of a tab of the dock (a click with the other button), and the one of a tab in a window.
const DOCKED: &[UiMenuItem] = &[UiMenuItem::new("Detach"), UiMenuItem::new("Split right"), UiMenuItem::new("Split down")];
const DETACHED: &[UiMenuItem] = &[UiMenuItem::new("Dock"), UiMenuItem::new("Split right"), UiMenuItem::new("Split down")];
/// The one of a tab when there are only windows ([`UiDock::show_windows`]).
const FLOATING: &[UiMenuItem] = &[UiMenuItem::new("Detach"), UiMenuItem::new("Split right"), UiMenuItem::new("Split down"), UiMenuItem::new("Close")];

impl<T: UiFormat + Hash> UiDockNode<T> {
    /// Draws it in `alloc`: `content` draws the shown tab of each leaf.
    fn show<D: UiDrawer>(&mut self, ui: &mut D, alloc: &UiAlloc, frame: &mut UiDockFrame, content: &mut impl FnMut(&mut D, &mut T)) {
        match self {
            Self::Split { axis, part, nodes } => {
                let mut scope = ui.ui_container_in(alloc, UiSeparatorAxis::Current);
                let axis = match axis {
                    UiAxis::X => UiSeparatorAxis::X,
                    UiAxis::Y => UiSeparatorAxis::Y,
                };
                scope.ui_set_margin_coef(0.);
                let [first_alloc, second_alloc] = scope.ui_splitter(UiVec::ZERO, axis, part);
                let [first, second] = &mut **nodes;
                first.show(&mut *scope, &first_alloc, frame, content);
                second.show(&mut *scope, &second_alloc, frame, content);
            }
            Self::Tabs { tabs, active } => {
                let leaf = frame.leaf;
                let first_tab = frame.tab;
                let home = if frame.in_window { frame.home } else { leaf };
                frame.leaf += 1;
                frame.tab += tabs.len();
                let rect = alloc.rect;
                if frame.drag.is_some() && ui.ui_drag_over(rect).is_some() {
                    frame.target = Some(UiDockTarget { leaf, rect, clip: alloc.clip, place: None });
                }
                let mut panel = ui.ui_panel_in(alloc, UiSeparatorAxis::Y);

                // The titles, in a bar: each one is dragged to move its tab.
                let height = toggle_look_size(&mut *panel, Some(&UiText::new("A")));
                let height = panel.ui_world(&height).y;
                panel.ui_set_margin_coef(0.);
                let mut bar = panel.ui_container(UiVec::new(UiFloat::ZERO, UiFloat::value(height)), UiSeparatorAxis::X);
                let style = bar.ui_style();
                let time = style.toggle.time;
                let line = bar.ui_world(&style.line) * 2.;
                for (index, tab) in tabs.iter().enumerate() {
                    let flat = first_tab + index;
                    let label = UiText::new(bar.with_ui(|ui| ui.text.write(tab)));
                    let size = toggle_look_size(&mut *bar, Some(&label));
                    bar.ui_set_margin_coef(0.);
                    let area = UiAreaPressable::new(size).draw_in(&mut *bar);
                    let interaction = area.value;
                    if interaction.pressed || interaction.clicked {
                        *active = index;
                    }
                    let selected = bar.ui_animate(area.id, if index == *active { 1. } else { 0. }, time);
                    draw_toggle_look(&mut *bar, &area, UiToggleLook::Tab, &interaction.look, selected, Some(&label));

                    bar.ui_drag(&interaction, area.rect, flat as u64);
                    if let Some(drag) = frame.drag
                        && drag.payload == flat as u64
                        && drag.source == interaction.id
                    {
                        frame.source = Some(UiDockSource { leaf, index, rect, home });
                    }
                    // Over a title: before it, or after it.
                    if frame.drag.is_some()
                        && bar.ui_drag_over(area.rect).is_some()
                        && let Some(cursor) = bar.ui_input().cursor.map(|cursor| bar.ui_pixel_to_world(cursor))
                    {
                        let after = cursor.x > area.rect.center().x;
                        let x = if after { area.rect.pos.x + area.rect.size.x } else { area.rect.pos.x };
                        let mark = Rect2::new(vec2(x - line / 2., area.rect.pos.y), vec2(line, area.rect.size.y));
                        let place = UiDockPlace::Tab(index + after as usize);
                        frame.target = Some(UiDockTarget { leaf, rect, clip: alloc.clip, place: Some((place, mark)) });
                    }

                    // Detached (or docked back) by a double click, or by its menu.
                    let split = |side| UiDockAction::Move { tab: flat, from: (leaf, index), leaf, place: UiDockPlace::Side(side) };
                    // Back in the docked leaf it came from.
                    let dock = UiDockAction::Move { tab: flat, from: (leaf, index), leaf: home, place: UiDockPlace::Tab(usize::MAX) };
                    let away = if frame.in_window && !frame.floating {
                        dock
                    } else {
                        let at = bar.ui_input().cursor.unwrap_or_default();
                        UiDockAction::Detach { tab: flat, at, size: rect.size, home }
                    };
                    if interaction.double_clicked {
                        frame.action = Some(away);
                    }
                    let menu = match (frame.in_window, frame.floating) {
                        (true, true) => FLOATING,
                        (true, false) => DETACHED,
                        _ => DOCKED,
                    };
                    match bar.ui_context_menu(&interaction, menu).map(|item| item.label) {
                        Some("Close") => frame.action = Some(dock),
                        Some("Split right") => frame.action = Some(split(UiSide::Right)),
                        Some("Split down") => frame.action = Some(split(UiSide::Bottom)),
                        Some(_) => frame.action = Some(away),
                        None => {}
                    }
                }
                let bar_rect = bar.rect();
                drop(bar);
                // Over the bar, after the titles: the last tab.
                if frame.drag.is_some()
                    && panel.ui_drag_over(bar_rect).is_some()
                    && frame.target.is_none_or(|target| target.leaf != leaf || target.place.is_none())
                {
                    frame.target = Some(UiDockTarget { leaf, rect, clip: alloc.clip, place: Some((UiDockPlace::Tab(usize::MAX), rect)) });
                }

                // The shown tab: its id is made from it, it keeps its state when it moves.
                if let Some(tab) = tabs.get_mut(*active) {
                    panel.ui_set_margin_coef(0.);
                    let body = panel.ui_alloc(UiVec::ZERO);
                    let id = frame.id.child_hint(UiID::hash_hint(&*tab));
                    let mut body = panel.ui_container_in(&UiAlloc { id, ..body }, UiSeparatorAxis::Y);
                    content(&mut *body, tab);
                }
            }
        }
    }
}

/// Parts of the ui (its tabs `T`: a file explorer, a code, a terminal...) in splits, like in an IDE. The bar between two parts
/// is dragged to resize them.
///
/// A tab is dragged by its title: a cross is shown in the middle of the leaf under it. Dropped on a square of the cross, it goes
/// in a new leaf on this side (the leaf is split), or among its tabs (the middle one, or its titles). Dropped anywhere else, it
/// is detached in a window, that can take tabs too. A double click on its title (or its menu, with the other button) detaches
/// it, or docks it back. The close button of a window docks its tabs back.
///
/// Each tab gives its title ([`UiFormat`]), and its id ([`Hash`]): what is in it keeps its state when it moves.
///
/// ```ignore
/// #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
/// enum Tab { Explorer, Code(usize), Terminal }
/// // impl Display for Tab: its title.
///
/// let codes = UiDockNode::split_x(0.5, UiDockNode::tab(Tab::Code(0)), UiDockNode::tab(Tab::Code(1)));
/// let right = UiDockNode::split_y(0.7, codes, UiDockNode::tab(Tab::Terminal));
/// let mut dock = UiDock::new(UiDockNode::split_x(0.2, UiDockNode::tab(Tab::Explorer), right));
/// loop {
///     ui.ui_dock(&mut dock, |ui, tab| match tab {
///         Tab::Explorer => explorer(ui),
///         Tab::Code(file) => code(ui, *file),
///         Tab::Terminal => terminal(ui),
///     });
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct UiDock<T> {
    /// The docked tabs.
    pub root: UiDockNode<T>,
    /// The detached ones: a window for each one, drawn over the rest.
    pub windows: Vec<UiDockWindow<T>>,
    /// How its windows are shown: in the window of the app, or each in its own window ([`UiWindowMode::Native`]). A tab can be
    /// dragged from a window to another one only in the window of the app.
    pub mode: UiWindowMode,
}
impl<T> Default for UiDock<T> {
    /// No tab.
    fn default() -> Self {
        Self::new(UiDockNode::default())
    }
}
impl<T> UiDock<T> {
    /// These tabs, docked: no window.
    pub fn new(root: UiDockNode<T>) -> Self {
        Self { root, windows: Vec::new(), mode: UiWindowMode::Ui }
    }
    pub fn with_mode(self, mode: UiWindowMode) -> Self {
        Self { mode, ..self }
    }

    /// The number of its tabs: docked, and in its windows.
    pub fn len(&self) -> usize {
        self.root.len() + self.windows.iter().map(|window| window.node.len()).sum::<usize>()
    }
    /// No tab.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Changes each of its tabs, docked or in a window: ex: their titles.
    pub fn for_each_mut(&mut self, mut f: impl FnMut(&mut T)) {
        self.nodes_mut().for_each(|node| node.for_each_mut(&mut f));
    }

    /// Its trees, in their order: the docked one, then the one of each window.
    fn nodes_mut(&mut self) -> impl Iterator<Item = &mut UiDockNode<T>> {
        std::iter::once(&mut self.root).chain(self.windows.iter_mut().map(|window| &mut window.node))
    }
    /// Does what was asked while it was drawn, then removes the empty leaves and windows.
    fn apply(&mut self, action: UiDockAction) {
        match action {
            UiDockAction::Move { tab, from, leaf, place } => {
                let mut index = tab;
                let Some(tab) = self.nodes_mut().find_map(|node| node.take(&mut index)) else { return };
                // Taken from before its place, in the same leaf: the place moved back.
                let place = match place {
                    UiDockPlace::Tab(index) if from.0 == leaf && from.1 < index => UiDockPlace::Tab(index - 1),
                    place => place,
                };
                let mut index = leaf;
                let leaf = self.nodes_mut().find_map(|node| node.leaf_mut(&mut index));
                match leaf {
                    Some(leaf) => leaf.insert(tab, place),
                    None => self.root.insert(tab, UiDockPlace::Tab(usize::MAX)),
                }
            }
            UiDockAction::Detach { tab, at, size, home } => {
                let mut index = tab;
                let Some(tab) = self.nodes_mut().find_map(|node| node.take(&mut index)) else { return };
                let id = self.windows.iter().map(|window| window.id + 1).max().unwrap_or(0);
                self.windows.push(UiDockWindow { id, node: UiDockNode::tab(tab), size: UiFloat::value_vec(size), home, at: Some(at) });
            }
            UiDockAction::Close { window } => {
                if window < self.windows.len() {
                    let window = self.windows.remove(window);
                    let mut home = Ord::min(window.home, self.root.leaves().saturating_sub(1));
                    if let Some(leaf) = self.root.leaf_mut(&mut home) {
                        let (tabs, active) = leaf.first_tabs_mut();
                        // Its first tab is shown.
                        *active = tabs.len();
                        window.node.move_into(tabs);
                    }
                }
            }
        }
        self.clean();
    }
    /// Removes the empty leaves and windows.
    fn clean(&mut self) {
        self.root.clean();
        self.windows.retain_mut(|window| {
            window.node.clean();
            !window.node.is_empty()
        });
    }
}
impl<T: PartialEq> UiDock<T> {
    /// It has `tab`: docked, or in a window.
    pub fn contains(&self, tab: &T) -> bool {
        self.root.contains(tab) || self.windows.iter().any(|window| window.node.contains(tab))
    }
    /// Shows `tab` in its leaf. `false`: it isn't in the dock.
    pub fn focus(&mut self, tab: &T) -> bool {
        match self.nodes_mut().find_map(|node| node.find_mut(tab)) {
            Some((_, active, index)) => {
                *active = index;
                true
            }
            None => false,
        }
    }
    /// Adds `tab` after `next_to` in its leaf, shown: ex: a file opened next to a code. In the first docked leaf if `next_to`
    /// isn't in the dock.
    pub fn insert_after(&mut self, tab: T, next_to: &T) {
        if let Some((tabs, active, index)) = self.nodes_mut().find_map(|node| node.find_mut(next_to)) {
            tabs.insert(index + 1, tab);
            *active = index + 1;
            return;
        }
        self.root.insert(tab, UiDockPlace::Tab(usize::MAX));
    }
}
/// Takes a tab out of the dock: ex: a file that is closed. `None`: it isn't in the dock.
impl<T: PartialEq> Remove<&T> for UiDock<T> {
    type Output = T;
    fn remove(&mut self, tab: &T) -> Option<T> {
        let (tabs, _, index) = self.nodes_mut().find_map(|node| node.find_mut(tab))?;
        let removed = tabs.remove(index);
        self.clean();
        Some(removed)
    }
}
impl<T: UiFormat + Hash> UiDock<T> {
    /// Draws its docked tabs in the next space of this size, then its windows over the rest: draw it after the rest. `content`
    /// draws the shown tab of each leaf. See [`UiDrawer::ui_dock`].
    pub fn show<D: UiDrawer>(&mut self, ui: &mut D, size: UiVec, content: impl FnMut(&mut D, &mut T)) {
        let alloc = ui.ui_alloc(size);
        self.show_in(ui, Some(&alloc), alloc.id, content);
    }

    /// Only draws its windows ([`Self::windows`]), over the rest: there is no docked part. For windows that are split, and merged by
    /// dragging the title of a tab to another one.
    ///
    /// Gives the tabs closed in this frame, with the button of their window or their menu: they aren't in the dock anymore. The
    /// docked ones ([`Self::root`]) count as closed.
    pub fn show_windows<D: UiDrawer>(&mut self, ui: &mut D, content: impl FnMut(&mut D, &mut T)) -> Vec<T> {
        let id = ui.ui_next_id();
        self.show_in(ui, None, id, content);
        let mut closed = Vec::new();
        std::mem::take(&mut self.root).move_into(&mut closed);
        closed
    }

    /// `docked`: where its docked tabs are drawn, if they are.
    fn show_in<D: UiDrawer>(&mut self, ui: &mut D, docked: Option<&UiAlloc>, dock_id: UiID, mut content: impl FnMut(&mut D, &mut T)) {
        let style = ui.ui_style();
        let drag = ui.with_ui(|ui| ui.memory.drag).filter(|drag| drag.moved);
        let y_up = ui.ui_current().y_up;
        let mut frame = UiDockFrame { id: dock_id, leaf: 0, tab: 0, drag, source: None, target: None, in_window: false, floating: docked.is_none(), home: 0, action: None };
        match docked {
            Some(alloc) => self.root.show(ui, alloc, &mut frame, &mut content),
            None => (frame.leaf, frame.tab) = (self.root.leaves(), self.root.len()),
        }
        let whole = docked.map_or_else(|| ui.ui_root().size, |alloc| alloc.rect.size);

        // The windows.
        frame.in_window = true;
        let docked = frame.leaf;
        let title_height = ui.ui_world(&style.window.title);
        for (index, window) in self.windows.iter_mut().enumerate() {
            let hint = (dock_id, window.id);
            let id = ui.ui_id(hint).ui_next_id();
            // Its title bar under the cursor, but all of it on the screen if it fits: from its center, in pixels from the center of
            // the viewport.
            if let Some(at) = window.at.take() {
                let viewport = ui.viewport().rect;
                let pixel_per_unit = ui.ui_resolution().pixel_per_unit.abs();
                let size = ui.ui_world(&window.size) * pixel_per_unit;
                let center = at + vec2(0., (size.y - title_height * pixel_per_unit.y) / 2.);
                let (min, max) = (viewport.pos + size / 2., viewport.pos + viewport.size - size / 2.);
                let fit = |center: float, min: float, max: float| if min <= max { center.clamp(min, max) } else { (min + max) / 2. };
                let center = vec2(fit(center.x, min.x, max.x), fit(center.y, min.y, max.y));
                ui.with_ui(|ui| {
                    ui.memory.positions.insert(id, center - viewport.pos - viewport.size / 2.);
                    // Of a window closed before, with the same id.
                    ui.memory.sizes.remove(&id);
                    ui.memory.windows.remove(&id);
                });
            }
            let title = match window.node.active_tab() {
                Some(tab) => ui.with_ui(|ui| ui.text.write(tab)),
                None => ui.ui_str(""),
            };
            frame.home = Ord::min(window.home, docked.saturating_sub(1));
            let mut open = true;
            let shown = UiWindow::new(UiText::title(title)).with_size(window.size).with_mode(self.mode).with_minimizable(true).with_maximizable(true).with_switchable(true);
            match ui.ui_id(hint).ui_window(&shown, &mut open) {
                Some(mut scope) => {
                    // Over the leaves under it.
                    let rect = scope.rect();
                    if frame.drag.is_some() && scope.ui_drag_over(rect).is_some() {
                        frame.target = None;
                    }
                    scope.ui_set_margin_coef(0.);
                    let inner = scope.ui_alloc(UiVec::ZERO);
                    window.node.show(&mut *scope, &inner, &mut frame, &mut content);
                }
                // Not drawn: its tabs keep their indices.
                None => {
                    frame.leaf += window.node.leaves();
                    frame.tab += window.node.len();
                }
            }
            if !open {
                frame.action = Some(UiDockAction::Close { window: index });
            }
        }

        // A tab of this dock dragged: where it would go, and it goes there when it is released.
        if let (Some(drag), Some(source)) = (frame.drag, frame.source) {
            let input = ui.ui_input();
            let cursor = input.cursor.unwrap_or_default();
            let world = ui.ui_pixel_to_world(cursor);
            let side = toggle_look_size(ui, Some(&UiText::new("A")));
            let side = ui.ui_world(&side).y * 1.2;
            let target = frame.target.and_then(|target| {
                let mut clip = ui.ui_clip(target.clip);
                let place = match target.place {
                    Some(place) => Some(place),
                    // The square of the cross under the cursor.
                    None => {
                        let cross = UiDockPlace::cross(target.rect, side, y_up);
                        let hot = cross.into_iter().find(|(_, square)| contains(*square, world)).map(|(place, _)| (place, place.preview(target.rect, y_up)));
                        if let Some((_, preview)) = hot {
                            clip.ui_paint(|theme, ui, style| theme.dock_preview(ui, style, preview));
                        }
                        for (place, square) in cross {
                            let part = place.preview(square.crop_margin_intersect(Vec2::splat(side * 0.15)), y_up);
                            clip.ui_paint(|theme, ui, style| theme.dock_target(ui, style, square, part, hot.is_some_and(|hot| hot.0 == place)));
                        }
                        return hot.map(|(place, _)| (target, place));
                    }
                };
                place.map(|(place, preview)| {
                    clip.ui_paint(|theme, ui, style| theme.dock_preview(ui, style, preview));
                    (target, place)
                })
            });
            if input.released {
                ui.with_ui(|ui| ui.memory.drag = None);
                let tab = drag.payload as usize;
                frame.action = Some(match target {
                    Some((target, place)) => UiDockAction::Move { tab, from: (source.leaf, source.index), leaf: target.leaf, place },
                    None => UiDockAction::Detach { tab, at: cursor, size: source.rect.size, home: source.home },
                });
            }
        }
        if let Some(action) = frame.action {
            let action = match action {
                // In a window as big as its leaf, but not as the whole dock.
                UiDockAction::Detach { tab, at, size, home } => UiDockAction::Detach { tab, at, size: size.min(whole * 0.6) + vec2(0., title_height), home },
                action => action,
            };
            self.apply(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tabs of each leaf, in their order.
    fn leaves(node: &UiDockNode<u32>) -> Vec<Vec<u32>> {
        match node {
            UiDockNode::Tabs { tabs, .. } => vec![tabs.clone()],
            UiDockNode::Split { nodes, .. } => nodes.iter().flat_map(leaves).collect(),
        }
    }

    #[test]
    fn a_tab_dropped_on_a_side_splits_the_leaf() {
        let mut dock = UiDock::new(UiDockNode::split_x(0.5, UiDockNode::tabs([0, 1]), UiDockNode::tab(2)));
        dock.apply(UiDockAction::Move { tab: 1, from: (0, 1), leaf: 1, place: UiDockPlace::Side(UiSide::Bottom) });
        assert_eq!(leaves(&dock.root), [vec![0], vec![2], vec![1]]);
        let UiDockNode::Split { nodes, .. } = &dock.root else { panic!("the root is still split") };
        assert!(matches!(&nodes[1], UiDockNode::Split { axis: UiAxis::Y, .. }));
    }

    #[test]
    fn a_leaf_left_empty_is_removed() {
        let mut dock = UiDock::new(UiDockNode::split_x(0.5, UiDockNode::tabs([0, 1]), UiDockNode::tab(2)));
        dock.apply(UiDockAction::Move { tab: 2, from: (1, 0), leaf: 0, place: UiDockPlace::Tab(usize::MAX) });
        assert_eq!(dock.root, UiDockNode::Tabs { tabs: vec![0, 1, 2], active: 2 });
    }

    #[test]
    fn a_tab_moves_among_the_tabs_of_its_leaf() {
        let mut dock = UiDock::new(UiDockNode::tabs([0, 1, 2]));
        // Dropped before the third one.
        dock.apply(UiDockAction::Move { tab: 0, from: (0, 0), leaf: 0, place: UiDockPlace::Tab(2) });
        assert_eq!(dock.root, UiDockNode::Tabs { tabs: vec![1, 0, 2], active: 1 });
        // On itself: nothing changes.
        dock.apply(UiDockAction::Move { tab: 1, from: (0, 1), leaf: 0, place: UiDockPlace::Tab(1) });
        assert_eq!(dock.root, UiDockNode::Tabs { tabs: vec![1, 0, 2], active: 1 });
    }

    #[test]
    fn a_detached_tab_goes_back_home() {
        let mut dock = UiDock::new(UiDockNode::split_x(0.5, UiDockNode::tabs([0, 1]), UiDockNode::tabs([2, 3])));
        dock.apply(UiDockAction::Detach { tab: 3, at: Vec2::ZERO, size: Vec2::ONE, home: 1 });
        assert_eq!(leaves(&dock.root), [vec![0, 1], vec![2]]);
        assert_eq!(dock.windows.len(), 1);
        assert_eq!(dock.len(), 4);
        // Another tab dropped in its window.
        dock.apply(UiDockAction::Move { tab: 0, from: (0, 0), leaf: 2, place: UiDockPlace::Tab(usize::MAX) });
        assert_eq!(leaves(&dock.windows[0].node), [vec![3, 0]]);
        // Closed: its tabs are back in the leaf it came from, the first one shown.
        dock.apply(UiDockAction::Close { window: 0 });
        assert!(dock.windows.is_empty());
        assert_eq!(leaves(&dock.root), [vec![1], vec![2, 3, 0]]);
        let UiDockNode::Split { nodes, .. } = &dock.root else { panic!("the root is still split") };
        assert_eq!(nodes[1], UiDockNode::Tabs { tabs: vec![2, 3, 0], active: 1 });
    }

    #[test]
    fn without_a_docked_part_a_closed_tab_leaves_the_dock() {
        let mut dock = UiDock::default();
        let node = UiDockNode::split_y(0.5, UiDockNode::tab(0), UiDockNode::tabs([1, 2]));
        dock.windows.push(UiDockWindow { id: 0, node, size: UiVec::ZERO, home: 0, at: None });
        // The leaf of index 0 is the docked one, always there: "Close" moves the tab in it.
        dock.apply(UiDockAction::Move { tab: 1, from: (2, 0), leaf: 0, place: UiDockPlace::Tab(usize::MAX) });
        assert_eq!((leaves(&dock.root), leaves(&dock.windows[0].node)), (vec![vec![1]], vec![vec![0], vec![2]]));
        dock.apply(UiDockAction::Close { window: 0 });
        assert!(dock.windows.is_empty());
        assert_eq!(leaves(&dock.root), [vec![1, 0, 2]]);
    }

    #[test]
    fn a_window_left_empty_is_removed() {
        let mut dock = UiDock::new(UiDockNode::tabs([0, 1]));
        dock.apply(UiDockAction::Detach { tab: 1, at: Vec2::ZERO, size: Vec2::ONE, home: 0 });
        dock.apply(UiDockAction::Move { tab: 1, from: (1, 0), leaf: 0, place: UiDockPlace::Side(UiSide::Left) });
        assert!(dock.windows.is_empty());
        assert_eq!(leaves(&dock.root), [vec![1], vec![0]]);
    }

    #[test]
    fn a_tab_is_focused_or_inserted() {
        let mut dock = UiDock::new(UiDockNode::split_x(0.5, UiDockNode::tabs([0, 1]), UiDockNode::tab(2)));
        assert!(dock.focus(&0));
        assert_eq!(dock.root.active_tab(), Some(&0));
        assert!(!dock.focus(&5));
        dock.insert_after(5, &2);
        assert!(dock.contains(&5));
        assert_eq!(leaves(&dock.root), [vec![0, 1], vec![2, 5]]);
        assert_eq!((Remove::remove(&mut dock, &2), Remove::remove(&mut dock, &2)), (Some(2), None));
        assert_eq!(Remove::remove(&mut dock, &5), Some(5));
        assert_eq!(leaves(&dock.root), [vec![0, 1]]);
    }
}
