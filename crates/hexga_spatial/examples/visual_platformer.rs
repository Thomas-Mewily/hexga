//! A platformer without player: entities inside entities, where each one is placed relatively to its parent.
//!
//! Every entity is a [`Node`], and a node is also a spatial: a [`SpatialIntFloat`] with its tiles (integers) and its kids (floats),
//! in its own coordinates. So a level, a train made of tiles or a planet with its moons are the same thing. Moving or turning a
//! node only changes its local matrix: everything inside it follows, and nothing moves in its spatial. A node with few entries
//! checks them one by one, a node with many of them uses an acceleration structure (see [`Content`]).
//!
//! Collisions: the orange layer (solid) and the violet layer (ghost) don't touch each other. The gray one (decor) touches nothing.
//!
//! - Left click: selects an entity. Held: moves it, or the camera on the background. Scroll: zooms.
//! - P / Middle click: the entity under the cursor becomes the parent of the selected one, which stays at the same place.
//!   On the background, the selected one is detached. X: detaches it too.
//! - Right click: shows / hides the spatials (the boxes of the accelerated ones are colored by their number of entries: blue for
//!   few, red for many) and the links from each parent to its kids.
//! - Space: pauses. C: the camera moves by itself again. WASD / arrows: move the camera.
//!
//! `cargo run -p hexga_spatial --example visual_platformer`
use hexga_engine::prelude::*;
use hexga_engine::random::RngDummy64;
use hexga_spatial::{SpatialHashGrid, SpatialLinear, SpatialTreeBi};
use std::cell::Cell;

/// A node with at least this number of entries gets an acceleration structure...
const ACCELERATED_FROM: usize = 12;
/// ...until it has less than this.
const LINEAR_UNDER: usize = 8;
const GRAVITY: float = 22.;
/// A press moving the cursor less than this (in pixels) is a click, not a drag.
const CLICK_DISTANCE: float = 4.;
/// Two shapes side by side touch, but don't overlap.
const EPSILON: float = 0.02;

type NodeId = hexga_engine::generational::gen_id::GenID<Node>;

/// What is in the spatial of a node.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Item {
    Tile,
    Kid(NodeId),
}

type Items<IA, FA> = SpatialIntFloat<Item, Item, 2, int, float, IA, FA>;
/// Where a kid is in the spatial of its parent.
type KidKey = SpatialID<Item, float, 2>;

/// The spatial of a node: its tiles and its kids, in its own coordinates.
enum Content {
    /// Every entry is checked by every query.
    Linear(Items<SpatialLinear, SpatialLinear>),
    Accelerated(Items<SpatialHashGrid<4>, SpatialTreeBi>),
}

/// Runs `$body` with `$items` bound to the spatial, whatever its acceleration.
macro_rules! with_content {
    ($content:expr, $items:ident => $body:expr) => {
        match $content {
            Content::Linear($items) => $body,
            Content::Accelerated($items) => $body,
        }
    };
}

impl Content {
    fn len(&self) -> usize {
        with_content!(self, items => items.len())
    }

    /// Adds or removes the acceleration structure. The entries keep their keys.
    fn update_acceleration(&mut self) {
        let len = self.len();
        match std::mem::replace(self, Content::Linear(___())) {
            Content::Linear(items) if len >= ACCELERATED_FROM => {
                *self = Content::Accelerated(SpatialIntFloat::new(SpatialOf::from_entities(items.int.into_entities()), SpatialOf::from_entities(items.float.into_entities())));
            }
            Content::Accelerated(items) if len < LINEAR_UNDER => {
                *self = Content::Linear(SpatialIntFloat::new(SpatialOf::from_entities(items.int.into_entities()), SpatialOf::from_entities(items.float.into_entities())));
            }
            same => *self = same,
        }
    }

    /// The tiles and the kids touching the area, in one query.
    fn query(&self, area: Rect2) -> Vec<(Item, Rect2)> {
        with_content!(self, items => {
            let view = items.view().cropped(area);
            view.iter().map(|entry| (*entry.value(), entry.bounding_box())).collect()
        })
    }
    fn kids(&self) -> Vec<NodeId> {
        with_content!(self, items => items.float.ids().filter_map(|id| match items.float[id] {
            Item::Kid(kid) => Some(kid),
            Item::Tile => None,
        }).collect())
    }
    fn bounding_box(&self) -> Option<Rect2> {
        with_content!(self, items => {
            let tiles = items.int.bounding_box().map(|rect| Rect2::new(rect.pos.to_float(), rect.size.to_float()));
            union(tiles, items.float.bounding_box())
        })
    }
}

/// What an entity can touch: only its own layer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layer {
    Solid,
    Ghost,
    Decor,
}
impl Layer {
    fn collides(self, other: Layer) -> bool {
        self == other && self != Layer::Decor
    }
    /// `light`: for the small entities, in front of the big ones.
    fn color(self, light: bool) -> Color {
        match (self, light) {
            (Layer::Solid, false) => Color::rgb(0.35, 0.12, 0.03),
            (Layer::Solid, true) => Color::rgb(1., 0.4, 0.05),
            (Layer::Ghost, false) => Color::rgb(0.14, 0.05, 0.35),
            (Layer::Ghost, true) => Color::rgb(0.45, 0.2, 1.),
            (Layer::Decor, false) => Color::rgb(0.03, 0.04, 0.06),
            (Layer::Decor, true) => Color::rgb(0.25, 0.3, 0.35),
        }
    }
}

/// What a node draws, in addition to its tiles and its kids.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    /// Nothing.
    Group,
    Box(Vec2),
    Ball(float),
}
impl Shape {
    fn bounding_box(self) -> Option<Rect2> {
        match self {
            Shape::Group => None,
            Shape::Box(size) => Some(Rect2::new_centered(Vec2::ZERO, size)),
            Shape::Ball(radius) => Some(Rect2::new_centered(Vec2::ZERO, Vec2::splat(radius * 2.))),
        }
    }
    fn contains(self, pos: Vec2) -> bool {
        match self {
            Shape::Group => false,
            Shape::Box(size) => pos.x.abs() * 2. <= size.x && pos.y.abs() * 2. <= size.y,
            Shape::Ball(radius) => pos.length() <= radius,
        }
    }
}

/// How a node moves with the time, relatively to its parent.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Motion {
    Still,
    /// Around its position, one turn every `period` seconds.
    Orbit { radius: float, period: float, phase: float },
    /// From its position minus `delta` to its position plus `delta`.
    BackAndForth { delta: Vec2, period: float, phase: float },
    /// Around itself.
    Spin { period: float },
    /// From `-angle` to `angle`, in turns.
    Swing { angle: float, period: float },
    /// Straight, until it touches something of its layer.
    Slide { velocity: Vec2 },
    /// Falls and bounces, while it has no parent.
    Fall { velocity: Vec2 },
}
impl Motion {
    /// The offset of the position and of the angle (in turns) at this time.
    fn at(self, time: float) -> (Vec2, float) {
        let wave = |period: float, phase: float| ((time / period + phase) * std::f64::consts::TAU as float).sin_cos();
        match self {
            Motion::Still | Motion::Slide { .. } | Motion::Fall { .. } => (Vec2::ZERO, 0.),
            Motion::Orbit { radius, period, phase } => {
                let (sin, cos) = wave(period, phase);
                (vec2(cos, sin) * radius, 0.)
            }
            Motion::BackAndForth { delta, period, phase } => (delta * wave(period, phase).0, 0.),
            Motion::Spin { period } => (Vec2::ZERO, (time / period).fract()),
            Motion::Swing { angle, period } => (Vec2::ZERO, wave(period, 0.).0 * angle),
        }
    }
}

struct Node {
    name: &'static str,
    layer: Layer,
    shape: Shape,
    motion: Motion,
    /// `None` only for the root.
    parent: Option<NodeId>,
    /// Where it is in the spatial of its parent.
    key: Option<KidKey>,
    content: Content,

    /// In the parent, without the motion.
    pos: Vec2,
    /// In turns.
    angle: float,

    /// From this node to its parent, with the motion.
    local: Mat3,
    /// From this node to the world: the one of its parent times the local one.
    global: Mat3,
    /// The global matrix of the previous frame: gives the speed of any point of the node.
    previous: Mat3,
}

impl Node {
    fn new(name: &'static str, layer: Layer, shape: Shape, pos: Vec2) -> Self {
        let local = affine(pos, 0.);
        Self {
            name,
            layer,
            shape,
            motion: Motion::Still,
            parent: None,
            key: None,
            content: Content::Linear(___()),
            pos,
            angle: 0.,
            local,
            global: local,
            previous: local,
        }
    }
    /// A node made of tiles: `#` in the lines, the first line on the top.
    fn tiles(name: &'static str, layer: Layer, pos: Vec2, lines: &[&str]) -> Self {
        let mut node = Self::new(name, layer, Shape::Group, pos);
        with_content!(&mut node.content, items => for (y, line) in lines.iter().rev().enumerate() {
            for (x, _) in line.chars().enumerate().filter(|(_, tile)| *tile == '#') {
                items.int.insert(rect2i(x as int, y as int, 1, 1), Item::Tile);
            }
        });
        node.content.update_acceleration();
        node
    }
    fn with_motion(self, motion: Motion) -> Self {
        Self { motion, ..self }
    }
    fn with_angle(self, angle: float) -> Self {
        Self { angle, ..self }
    }

    /// Everything inside it, in its own coordinates.
    fn bounding_box(&self) -> Option<Rect2> {
        union(self.shape.bounding_box(), self.content.bounding_box())
    }
    /// The same box, in the coordinates of its parent.
    fn rect_in_parent(&self) -> Rect2 {
        // An empty node is a point.
        transform_rect(&self.local, self.bounding_box().unwrap_or(Rect2::new(Vec2::ZERO, Vec2::ZERO)))
    }
}

fn union(a: Option<Rect2>, b: Option<Rect2>) -> Option<Rect2> {
    match (a, b) {
        (Some(a), Some(b)) => {
            let (min, max) = (a.pos, a.pos + a.size);
            let (other_min, other_max) = (b.pos, b.pos + b.size);
            Some(Rect2::from_min_max(
                vec2(float::min(min.x, other_min.x), float::min(min.y, other_min.y)),
                vec2(float::max(max.x, other_max.x), float::max(max.y, other_max.y)),
            ))
        }
        (a, b) => a.or(b),
    }
}

/// A rotation (in turns) then a translation.
fn affine(pos: Vec2, angle: float) -> Mat3 {
    let (sin, cos) = (angle * std::f64::consts::TAU as float).sin_cos();
    Mat3::from_col(vector3(vec3(cos, sin, 0.), vec3(-sin, cos, 0.), vec3(pos.x, pos.y, 1.)))
}
/// The position and the angle of an [`affine`] matrix.
fn affine_parts(matrix: &Mat3) -> (Vec2, float) {
    let x_axis = matrix.transform_vector(vec2(1., 0.));
    (matrix.transform_point(Vec2::ZERO), x_axis.y.atan2(x_axis.x) / std::f64::consts::TAU as float)
}
fn inverse(matrix: &Mat3) -> Mat3 {
    matrix.inverse().expect("a rotation and a translation")
}
/// The same transformation for the renderer, which is in 3D.
fn to_mat4(matrix: &Mat3) -> Mat4 {
    let (x, y, pos) = (matrix.transform_vector(vec2(1., 0.)), matrix.transform_vector(vec2(0., 1.)), matrix.transform_point(Vec2::ZERO));
    Mat4::from_col(vector4(vec4(x.x, x.y, 0., 0.), vec4(y.x, y.y, 0., 0.), vec4(0., 0., 1., 0.), vec4(pos.x, pos.y, 0., 1.)))
}
/// The box around the transformed rectangle.
fn transform_rect(matrix: &Mat3, rect: Rect2) -> Rect2 {
    let center = matrix.transform_point(rect.center());
    let (x, y) = (matrix.transform_vector(vec2(rect.size.x, 0.)), matrix.transform_vector(vec2(0., rect.size.y)));
    Rect2::new_centered(center, vec2(x.x.abs() + y.x.abs(), x.y.abs() + y.y.abs()))
}

/// A ball inside something, in the world.
struct Contact {
    /// Where the ball has to go, and how far.
    normal: Vec2,
    depth: float,
    /// The speed of what it touches.
    velocity: Vec2,
}

struct Scene {
    nodes: GenVec<Node>,
    /// The world: the node of the entities without parent.
    root: NodeId,
    time: float,
    /// The nodes that move by themselves with collisions.
    sliding: Vec<NodeId>,
    falling: Vec<NodeId>,
    /// The entries given by the spatials since the last refresh of the title.
    checked: Cell<usize>,
}

impl Scene {
    fn new() -> Self {
        let mut nodes = GenVec::new();
        let root = nodes.insert(Node::new("world", Layer::Decor, Shape::Group, Vec2::ZERO));
        Self { nodes, root, time: 0., sliding: Vec::new(), falling: Vec::new(), checked: Cell::new(0) }
    }

    fn add(&mut self, parent: NodeId, node: Node) -> NodeId {
        let motion = node.motion;
        let id = self.nodes.insert(node);
        match motion {
            Motion::Slide { .. } => self.sliding.push(id),
            Motion::Fall { .. } => self.falling.push(id),
            _ => {}
        }
        self.attach(id, parent);
        id
    }

    fn attach(&mut self, id: NodeId, parent: NodeId) {
        let rect = self.nodes[id].rect_in_parent();
        let content = &mut self.nodes[parent].content;
        let key = with_content!(content, items => items.float.insert(rect, Item::Kid(id)));
        content.update_acceleration();
        let node = &mut self.nodes[id];
        (node.parent, node.key) = (Some(parent), Some(key));
        self.refresh(id);
    }

    /// `ancestor` is `id`, its parent, the parent of its parent...
    fn is_inside(&self, id: NodeId, ancestor: NodeId) -> bool {
        let mut current = Some(id);
        while let Some(id) = current {
            if id == ancestor {
                return true;
            }
            current = self.nodes[id].parent;
        }
        false
    }

    /// Changes the parent of a node, which stays at the same place in the world. A node can't go inside itself.
    fn set_parent(&mut self, id: NodeId, parent: NodeId) -> bool {
        let Some(old) = self.nodes[id].parent else {
            return false;
        };
        if old == parent || self.is_inside(parent, id) {
            return false;
        }
        let key = self.nodes[id].key.unwrap();
        let content = &mut self.nodes[old].content;
        with_content!(content, items => items.float.remove(key));
        content.update_acceleration();

        let local = inverse(&self.nodes[parent].global) * self.nodes[id].global;
        let node = &mut self.nodes[id];
        let (pos, angle) = affine_parts(&local);
        let (offset, turn) = node.motion.at(self.time);
        (node.pos, node.angle) = (pos - offset, angle - turn);
        self.attach(id, parent);
        true
    }

    /// Computes the matrices of a node and of everything inside it, then where they are in the spatial of their parent.
    fn update_matrices(&mut self, id: NodeId, parent: &Mat3) {
        let node = &mut self.nodes[id];
        let (offset, turn) = node.motion.at(self.time);
        node.local = affine(node.pos + offset, node.angle + turn);
        node.global = *parent * node.local;
        let global = node.global;
        for kid in node.content.kids() {
            self.update_matrices(kid, &global);
            let (key, rect) = (self.nodes[kid].key.unwrap(), self.nodes[kid].rect_in_parent());
            with_content!(&mut self.nodes[id].content, items => items.float.set_rect(key, rect));
        }
    }
    /// The same for a node that just changed.
    fn refresh(&mut self, id: NodeId) {
        let parent = self.nodes[id].parent.unwrap();
        let global = self.nodes[parent].global;
        self.update_matrices(id, &global);
        let (key, rect) = (self.nodes[id].key.unwrap(), self.nodes[id].rect_in_parent());
        with_content!(&mut self.nodes[parent].content, items => items.float.set_rect(key, rect));
    }

    fn query(&self, id: NodeId, area: Rect2) -> Vec<(Item, Rect2)> {
        let found = self.nodes[id].content.query(area);
        self.checked.set(self.checked.get() + found.len());
        found
    }

    fn update(&mut self, dt: float) {
        self.time += dt;
        for node in self.nodes.values_mut() {
            node.previous = node.global;
        }
        let root = self.root;
        self.update_matrices(root, &Mat3::IDENTITY);
        for id in self.sliding.clone() {
            self.slide(id, dt);
        }
        for id in self.falling.clone() {
            if self.nodes[id].parent == Some(root) {
                self.fall(id, dt);
            }
        }
    }

    /// Goes back when it touches something of its layer.
    fn slide(&mut self, id: NodeId, dt: float) {
        let Motion::Slide { velocity } = self.nodes[id].motion else { return };
        // Already inside something (ex: dropped there): lets it go out.
        let was_free = !self.is_blocked(id);
        self.nodes[id].pos += velocity * dt;
        self.refresh(id);
        if was_free && self.is_blocked(id) {
            let node = &mut self.nodes[id];
            node.pos -= velocity * dt;
            node.motion = Motion::Slide { velocity: -velocity };
            self.refresh(id);
        }
    }

    /// A tile or a box of the node (or of what is inside it) is in something of its layer, outside of the node.
    fn is_blocked(&self, id: NodeId) -> bool {
        self.any_part(id, &mut |layer, global, rect| {
            let to_root = inverse(&self.nodes[self.root].global) * *global;
            self.touches(self.root, &to_root, rect.expand(-EPSILON), layer, id)
        })
    }
    /// Every tile and every box inside the node, with its layer and its matrix, until `f` gives `true`.
    fn any_part(&self, id: NodeId, f: &mut impl FnMut(Layer, &Mat3, Rect2) -> bool) -> bool {
        let node = &self.nodes[id];
        if node.layer == Layer::Decor && node.content.len() == 0 {
            return false;
        }
        if let Shape::Box(_) = node.shape
            && f(node.layer, &node.global, node.shape.bounding_box().unwrap())
        {
            return true;
        }
        let Some(all) = node.content.bounding_box() else { return false };
        self.query(id, all).into_iter().any(|(item, rect)| match item {
            Item::Tile => f(node.layer, &node.global, rect),
            Item::Kid(kid) => self.any_part(kid, f),
        })
    }
    /// Something in `id` touches `rect`, apart from the node `skip`. `to_node` goes from the coordinates of `rect` to the ones of `id`.
    fn touches(&self, id: NodeId, to_node: &Mat3, rect: Rect2, layer: Layer, skip: NodeId) -> bool {
        let node = &self.nodes[id];
        let area = transform_rect(to_node, rect);
        if let Shape::Box(_) = node.shape
            && node.layer.collides(layer)
            && node.shape.bounding_box().unwrap().intersect(area).is_some()
        {
            return true;
        }
        self.query(id, area).into_iter().any(|(item, _)| match item {
            Item::Tile => node.layer.collides(layer),
            Item::Kid(kid) => kid != skip && self.touches(kid, &(inverse(&self.nodes[kid].local) * *to_node), rect, layer, skip),
        })
    }

    fn fall(&mut self, id: NodeId, dt: float) {
        let Motion::Fall { mut velocity } = self.nodes[id].motion else { return };
        let Shape::Ball(radius) = self.nodes[id].shape else { return };
        let layer = self.nodes[id].layer;
        let mut pos = self.nodes[id].pos;

        velocity.y -= GRAVITY * dt;
        pos += velocity * dt;
        // The deepest contact first: the other ones are often already solved by it (ex: the next tile of a floor).
        for _ in 0..4 {
            let mut deepest: Option<Contact> = None;
            self.contacts(self.root, pos, radius, layer, id, dt, &mut |contact| {
                if deepest.as_ref().is_none_or(|deepest| contact.depth > deepest.depth) {
                    deepest = Some(contact);
                }
            });
            let Some(contact) = deepest else { break };
            pos += contact.normal * contact.depth;
            let relative = velocity - contact.velocity;
            let speed = relative.x * contact.normal.x + relative.y * contact.normal.y;
            if speed < 0. {
                let bounce = if speed < -2. { 0.5 } else { 0. };
                velocity -= contact.normal * (speed * (1. + bounce));
                // Slows down along the surface: carried by what moves.
                let along = velocity - contact.velocity;
                velocity -= along * float::min(dt * 1.5, 1.);
            }
        }
        if pos.y < -25. {
            // Comes back from the sky.
            pos = vec2((pos.x * 7.3 + self.time * 11.).rem_euclid(60.) - 30., 30.);
            velocity = Vec2::ZERO;
        }
        self.nodes[id].pos = pos;
        self.nodes[id].motion = Motion::Fall { velocity };
        self.refresh(id);
    }

    /// Gives what a ball touches in the node `id`. `center` is in the coordinates of the node: nothing is scaled, so the radius
    /// is the same everywhere.
    fn contacts(&self, id: NodeId, center: Vec2, radius: float, layer: Layer, skip: NodeId, dt: float, f: &mut impl FnMut(Contact)) {
        let node = &self.nodes[id];
        let mut touch = |closest: Vec2, normal: Vec2, depth: float| {
            if depth > 0. {
                let point = node.global.transform_point(closest);
                let velocity = (point - node.previous.transform_point(closest)) / dt;
                // Teleported (ex: dragged by the user): doesn't throw the balls away.
                let velocity = if velocity.length() > 20. { Vec2::ZERO } else { velocity };
                f(Contact { normal: node.global.transform_vector(normal), depth, velocity });
            }
        };
        let mut touch_rect = |rect: Rect2| {
            let closest = vec2(center.x.clamp(rect.pos.x, rect.pos.x + rect.size.x), center.y.clamp(rect.pos.y, rect.pos.y + rect.size.y));
            let direction = center - closest;
            let distance = direction.length();
            if distance > 0. {
                touch(closest, direction / distance, radius - distance);
            } else {
                // The center is inside: out by the nearest side.
                let (from_middle, half) = (center - rect.center(), rect.size / 2.);
                let out = vec2(half.x - from_middle.x.abs(), half.y - from_middle.y.abs());
                let normal = if out.x < out.y { vec2(from_middle.x.signum(), 0.) } else { vec2(0., from_middle.y.signum()) };
                touch(closest, normal, radius + float::min(out.x, out.y));
            }
        };

        let collides = node.layer.collides(layer);
        let mut kids = Vec::new();
        for (item, rect) in self.query(id, Rect2::new_centered(center, Vec2::splat(radius * 2.))) {
            match item {
                Item::Tile if collides => touch_rect(rect),
                Item::Tile => {}
                Item::Kid(kid) => kids.push(kid),
            }
        }
        match node.shape {
            Shape::Box(_) if collides => touch_rect(node.shape.bounding_box().unwrap()),
            Shape::Ball(other) if collides && center != Vec2::ZERO => {
                let distance = center.length();
                touch(center / distance * other, center / distance, radius + other - distance);
            }
            _ => {}
        }
        for kid in kids {
            if kid != skip {
                let center = inverse(&self.nodes[kid].local).transform_point(center);
                self.contacts(kid, center, radius, layer, skip, dt, f);
            }
        }
    }

    /// The entity drawn at this position of the node, the one in front.
    fn pick(&self, id: NodeId, pos: Vec2) -> Option<NodeId> {
        let node = &self.nodes[id];
        // A bit larger than a point, for the small entities.
        let found = self.query(id, Rect2::new_centered(pos, Vec2::splat(0.1)));
        for (item, _) in found.iter().rev() {
            if let Item::Kid(kid) = item
                && let Some(kid) = self.pick(*kid, inverse(&self.nodes[*kid].local).transform_point(pos))
            {
                return Some(kid);
            }
        }
        let on_tile = found.iter().any(|(item, _)| *item == Item::Tile);
        (on_tile || node.shape.contains(pos)).then_some(id)
    }

    /// `area`: what is visible, in the coordinates of the parent.
    fn draw(&self, id: NodeId, area: Rect2) {
        let node = &self.nodes[id];
        let area = transform_rect(&inverse(&node.local), area);
        Draw.push_matrix(Draw.matrix() * to_mat4(&node.local));
        let color = node.layer.color(false);
        let found = self.query(id, area);
        for (_, rect) in found.iter().filter(|(item, _)| *item == Item::Tile) {
            (color, rect.expand(-0.03)).draw();
        }
        match node.shape {
            Shape::Group => {}
            Shape::Box(size) => (color, Rect2::new_centered(Vec2::ZERO, size)).draw(),
            Shape::Ball(radius) => (node.layer.color(true), Circle::new(Vec2::ZERO, radius)).draw(),
        }
        for (item, _) in found {
            if let Item::Kid(kid) = item {
                self.draw(kid, area);
            }
        }
        Draw.pop_matrix();
    }

    /// The spatial of the node and of everything inside it, each one in its own coordinates: they turn with their node.
    fn draw_spatials(&self, id: NodeId) {
        let node = &self.nodes[id];
        Draw.push_matrix(Draw.matrix() * to_mat4(&node.local));
        match &node.content {
            Content::Linear(items) => {
                // Only one box: every entry is checked.
                if items.len() > 0 && id != self.root {
                    DrawOutline::new(node.content.bounding_box().unwrap()).with_color(Color::rgb(0.12, 0.12, 0.15)).draw();
                }
            }
            Content::Accelerated(items) => {
                for (cell, count) in items.int.index().cells() {
                    DrawOutline::new(items.int.index().cell_rect(cell)).with_color(heat(count as float / 12.)).draw();
                }
                items.float.index().for_each_box(|rect, _, count| {
                    DrawOutline::new(*rect).with_color(heat(count as float / 12.)).draw();
                });
            }
        }
        for kid in node.content.kids() {
            self.draw_spatials(kid);
        }
        Draw.pop_matrix();
    }

    /// The links from each parent to its kids, in the world.
    fn draw_links(&self, id: NodeId, depth: usize) {
        let node = &self.nodes[id];
        let from = node.global.transform_point(Vec2::ZERO);
        for kid in node.content.kids() {
            if id != self.root {
                let to = self.nodes[kid].global.transform_point(Vec2::ZERO);
                let color = [Color::rgb(0., 0.6, 0.6), Color::rgb(0., 0.6, 0.1), Color::rgb(0.7, 0.6, 0.), Color::rgb(0.8, 0.1, 0.1)][depth % 4];
                DashedLine::new(Segment2::new(from, to)).with_dash(0.3, 0.2).moving(DashDirection::Forward, 1.).with_color(color).draw();
                // A ring for what moves by itself, a disk for the others.
                (color, LineBound::new(to, self.nodes[kid].motion == Motion::Still)).draw();
            }
            self.draw_links(kid, if id == self.root { 0 } else { depth + 1 });
        }
    }

    fn draw_selected(&self, id: NodeId) {
        let node = &self.nodes[id];
        Draw.push_matrix(Draw.matrix() * to_mat4(&node.global));
        if let Some(rect) = node.bounding_box() {
            DrawOutline::new(rect.expand(0.1)).with_color(Color::YELLOW).draw();
        }
        Draw.pop_matrix();
        // Up to the root.
        let mut current = id;
        while let Some(parent) = self.nodes[current].parent.filter(|parent| *parent != self.root) {
            let line = [current, parent].map(|id| self.nodes[id].global.transform_point(Vec2::ZERO));
            (Color::YELLOW, Segment2::new(line[0], line[1])).draw();
            current = parent;
        }
    }

    fn depth(&self, id: NodeId) -> usize {
        self.nodes[id].content.kids().into_iter().map(|kid| 1 + self.depth(kid)).max().unwrap_or(0)
    }
}

/// From blue (`0`) to red (`1`).
fn heat(t: float) -> Color {
    let t = t.clamp(0., 1.);
    Color::rgb(0.03 + 0.9 * t, 0.2 - 0.15 * t, 0.8 - 0.75 * t)
}

fn load() -> Scene {
    let mut scene = Scene::new();
    let root = scene.root;
    let mut rng = RngDummy64::from_seed(8);

    // The ground: many tiles, so it is accelerated.
    scene.add(root, Node::tiles("ground", Layer::Solid, vec2(-30., -6.), &[
        "#                          ####                            #",
        "#          ###            ######                 ###       #",
        "######   ########     ###########    ########  ########  ###",
        "######   ########     ###########    ########  ########  ###",
    ]));

    // Platforms around a wheel. They turn the other way to stay flat, and each one has its own planet, with its moons.
    let wheel = scene.add(root, Node::new("wheel", Layer::Decor, Shape::Ball(0.6), vec2(-16., 8.)).with_motion(Motion::Spin { period: 24. }));
    for i in 0..5 {
        let (sin, cos) = (i as float / 5. * std::f64::consts::TAU as float).sin_cos();
        let platform = Node::new("platform", Layer::Solid, Shape::Box(vec2(3.6, 0.5)), vec2(cos, sin) * 6.).with_motion(Motion::Spin { period: -24. });
        let platform = scene.add(wheel, platform);
        let orbit = |radius: float, period: float| Motion::Orbit { radius, period, phase: i as float / 5. };
        let planet = scene.add(platform, Node::new("planet", Layer::Ghost, Shape::Ball(0.35), vec2(0., 0.4)).with_motion(orbit(1.7, 5.)));
        let moon = scene.add(planet, Node::new("moon", Layer::Decor, Shape::Ball(0.16), Vec2::ZERO).with_motion(orbit(0.7, 2.)));
        scene.add(moon, Node::new("satellite", Layer::Decor, Shape::Ball(0.07), Vec2::ZERO).with_motion(orbit(0.3, 0.8)));
    }

    // An elevator made of tiles, with a grid turning inside it, with a swing inside it.
    let elevator = Node::tiles("elevator", Layer::Solid, vec2(5., 3.), &["#     #", "#######"]);
    let elevator = scene.add(root, elevator.with_motion(Motion::BackAndForth { delta: vec2(0., 3.5), period: 9., phase: 0. }));
    let cross = scene.add(elevator, Node::new("pivot", Layer::Decor, Shape::Ball(0.3), vec2(3.5, 5.)).with_motion(Motion::Spin { period: 11. }));
    scene.add(cross, Node::tiles("cross", Layer::Solid, vec2(-2.5, -2.5), &["  #  ", "  #  ", "#####", "  #  ", "  #  "]));
    for x in [-3., 3.] {
        let rope = scene.add(cross, Node::new("rope", Layer::Decor, Shape::Ball(0.1), vec2(x, 0.)).with_motion(Motion::Swing { angle: 0.12, period: 2.5 }));
        scene.add(rope, Node::new("lantern", Layer::Ghost, Shape::Box(vec2(0.5, 0.7)), vec2(0., -1.4)));
    }

    // Trains on the same track: the solid ones bounce on each other, the ghost one goes through them.
    for (name, layer, x, speed) in [("train", Layer::Solid, -12., 3.), ("train", Layer::Solid, 10., -4.), ("ghost train", Layer::Ghost, 0., 6.)] {
        let train = scene.add(root, Node::tiles(name, layer, vec2(x, 18.), &["##  ##", "######"]).with_motion(Motion::Slide { velocity: vec2(speed, 0.) }));
        for x in [1., 5.] {
            let wheel = scene.add(train, Node::new("train wheel", Layer::Decor, Shape::Ball(0.45), vec2(x, 0.)).with_motion(Motion::Spin { period: -18. / speed }));
            scene.add(wheel, Node::new("bolt", Layer::Ghost, Shape::Ball(0.1), vec2(0.28, 0.)));
        }
    }
    for (layer, x) in [(Layer::Solid, -27.), (Layer::Solid, 26.), (Layer::Ghost, -29.), (Layer::Ghost, 28.)] {
        scene.add(root, Node::new("buffer", layer, Shape::Box(vec2(1., 3.)), vec2(x, 19.)));
    }

    // A cloud with many kids, each one moving: accelerated by a tree.
    let cloud = scene.add(root, Node::new("cloud", Layer::Decor, Shape::Group, vec2(18., 10.)).with_motion(Motion::BackAndForth { delta: vec2(5., 0.), period: 20., phase: 0. }));
    for _ in 0..160 {
        let mut random = |min: float, max: float| rng.random_inside::<float, _>(&(min..max));
        let (angle, distance) = (random(0., std::f64::consts::TAU as float), random(0., 1.).sqrt());
        let pos = vec2(angle.cos() * 7., angle.sin() * 3.) * distance;
        let motion = Motion::BackAndForth { delta: vec2(0., 0.3), period: random(1.5, 4.), phase: random(0., 1.) };
        scene.add(cloud, Node::new("drop", Layer::Decor, Shape::Ball(random(0.06, 0.16)), pos).with_motion(motion));
    }

    // A tilted slope for the ghosts only: the solid balls fall through it.
    scene.add(root, Node::tiles("ghost slope", Layer::Ghost, vec2(8., 0.), &["##############"]).with_angle(0.03));
    scene.add(root, Node::tiles("ghost slope", Layer::Ghost, vec2(-28., 3.), &["############"]).with_angle(-0.03));

    for i in 0..44 {
        let mut random = |min: float, max: float| rng.random_inside::<float, _>(&(min..max));
        let layer = if i % 3 == 0 { Layer::Ghost } else { Layer::Solid };
        let ball = Node::new("ball", layer, Shape::Ball(random(0.25, 0.5)), vec2(random(-28., 28.), random(10., 60.)));
        scene.add(root, ball.with_motion(Motion::Fall { velocity: Vec2::ZERO }));
    }
    scene
}

/// What is visible: moves by itself along the level, until the user moves it.
struct Camera {
    center: Vec2,
    height: float,
    automatic: bool,
    time: float,
}
impl Camera {
    fn focus(&self) -> FocusRect {
        FocusRect::new(Rect2::new_centered(self.center, Vec2::splat(self.height)))
    }

    /// `focused`: what was visible with [`Self::focus`]. `grabbed`: the left button holds the background.
    fn update(&mut self, dt: float, focused: &FocusedRect, grabbed: bool) {
        let keys = Input.direction_float(DpadAction::arrows()) + Input.direction_float(DpadAction::wasd());
        let mut delta = keys * self.height * 0.7 * dt;
        if grabbed {
            let pixel = Input.mouse_pos();
            delta -= focused.pixel_to_world(pixel) - focused.pixel_to_world(pixel - Input.mouse_delta());
        }
        if delta != Vec2::ZERO {
            self.automatic = false;
            self.center += delta;
        }
        // Zooms around the cursor.
        let wheel = Input.mouse_wheel().y.clamp(-3., 3.);
        if wheel != 0. {
            self.automatic = false;
            let height = (self.height * (0.9 as float).powf(wheel)).clamp(3., 120.);
            let cursor = focused.pixel_to_world(Input.mouse_pos());
            self.center = cursor + (self.center - cursor) * (height / self.height);
            self.height = height;
        }
        if Input.is_pressed(KeyCode::C) {
            self.automatic = true;
        }
        if self.automatic {
            self.time += dt;
            let target = vec2((self.time * 0.22).sin() * 11., 7.5 + (self.time * 0.31).sin() * 1.5);
            let coef = float::min(dt * 2., 1.);
            self.center += (target - self.center) * coef;
            self.height += (28. - self.height) * coef;
        }
    }
}

#[hexga_engine::main]
async fn main() {
    let mut scene = load();
    let mut camera = Camera { center: vec2(0., 7.5), height: 28., automatic: true, time: 0. };
    let mut selected: Option<NodeId> = None;
    // The node held by the left button, and the vector from the cursor to it.
    let mut held: Option<(NodeId, Vec2)> = None;
    let mut holds_background = false;
    let mut dragged: float = 0.;
    // Toggled by a right click.
    let mut debug = true;
    let mut paused = false;
    let mut last_title: Option<Time> = None;
    let mut updates = 0;
    let mut update_time = Time::ZERO;

    loop {
        let frame = AppLoop.next_frame().await;
        let dt = frame.dt.secs().clamp(1e-4, 1. / 30.);

        // What the user saw when clicking.
        let visible = camera.focus().focus_in(Draw.viewport().area);
        let cursor = visible.pixel_to_world(Input.mouse_pos());
        let root = scene.root;
        // The node held by the cursor doesn't hide the one behind.
        let under_cursor = scene.pick(root, cursor);

        if Input.is_pressed(MouseButton::Left) {
            dragged = 0.;
            held = under_cursor.map(|id| (id, scene.nodes[id].global.transform_point(Vec2::ZERO) - cursor));
            holds_background = held.is_none();
            selected = under_cursor.or(selected);
        }
        if Input.is_down(MouseButton::Left) {
            dragged += Input.mouse_delta().length();
        } else {
            if Input.is_released(MouseButton::Left) && holds_background && dragged < CLICK_DISTANCE {
                selected = None;
            }
            held = None;
            holds_background = false;
        }
        if let Some((id, offset)) = held.filter(|_| dragged >= CLICK_DISTANCE) {
            let parent = scene.nodes[id].parent.unwrap();
            let pos = inverse(&scene.nodes[parent].global).transform_point(cursor + offset);
            let time = scene.time;
            let node = &mut scene.nodes[id];
            node.pos = pos - node.motion.at(time).0;
            if let Motion::Fall { velocity } = &mut node.motion {
                *velocity = Vec2::ZERO;
            }
            scene.refresh(id);
        }
        if let Some(id) = selected {
            if Input.is_pressed(MouseButton::Middle) || Input.is_pressed(KeyCode::P) {
                scene.set_parent(id, under_cursor.unwrap_or(root));
                last_title = None;
            }
            if Input.is_pressed(KeyCode::X) {
                scene.set_parent(id, root);
                last_title = None;
            }
        }
        if Input.is_pressed(MouseButton::Right) {
            debug.toggle();
        }
        if Input.is_pressed(KeyCode::Space) {
            paused.toggle();
        }
        camera.update(dt, &visible, holds_background);

        if !paused {
            let start = Time::since_launch();
            scene.update(dt);
            update_time += start.elapsed_since_launch();
            updates += 1;
        }

        {
            let focused = Draw.focus(camera.focus());
            (Color::rgb(0.004, 0.006, 0.012), focused.got).draw();
            Draw.set_thickness(UiNumber::pixel(1.5).to_world());
            if debug {
                scene.draw_spatials(root);
            }
            scene.draw(root, focused.got);
            if debug {
                scene.draw_links(root, 0);
            }
            if let Some(id) = selected {
                Draw.set_thickness(UiNumber::pixel(3.).to_world());
                scene.draw_selected(id);
            }
        }

        if last_title.is_none_or(|time| time.elapsed_since_launch() >= Time::from_secs(0.5)) {
            let accelerated = scene.nodes.values().filter(|node| matches!(node.content, Content::Accelerated(_))).count();
            let tiles: usize = scene.nodes.values().map(|node| with_content!(&node.content, items => items.int.len())).sum();
            let selection = match selected {
                Some(id) => {
                    let mut path = vec![scene.nodes[id].name];
                    let mut current = id;
                    while let Some(parent) = scene.nodes[current].parent {
                        path.push(scene.nodes[parent].name);
                        current = parent;
                    }
                    path.join(" < ")
                }
                None => "click an entity".to_owned(),
            };
            CurrentWindow.set_title(format!(
                "{selection} | {} entities up to {} levels deep, {tiles} tiles, {accelerated} accelerated spatials | per frame: update {:.2} ms, {} entries found",
                scene.nodes.len() - 1,
                scene.depth(root),
                update_time.millis() / Ord::max(updates, 1) as float,
                scene.checked.take() / Ord::max(updates, 1),
            ));
            (updates, update_time, last_title) = (0, Time::ZERO, Some(Time::since_launch()));
        }
    }
}
