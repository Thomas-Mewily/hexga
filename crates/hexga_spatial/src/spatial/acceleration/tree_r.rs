//! [`SpatialTreeROf`]: an R-tree, a balanced tree of the bounding boxes of the entities, with a limit that is a
//! constant ([`SpatialTreeR`]) or a value ([`SpatialTreeRRuntime`]).
use super::*;

/// An R-tree: the entities are grouped by [`SpatialTreeRPolicy::max_children`] at most in the leaves, the leaves in nodes,
/// and so on, each node knowing the bounding box of its children. A query only goes down the nodes it touches.
/// `Policy` gives the limit: a constant ([`SpatialTreeRPolicyConst`]) or a value chosen at runtime ([`SpatialTreeRPolicyRuntime`]).
///
/// Unlike a grid or an [orthtree](SpatialTreeBi), the boxes follow the entities instead of splitting the space:
/// good for entities of any size, spread unevenly, in any dimension. The tree stays balanced: the groups are split
/// when full (with Guttman's quadratic split), and the entities of a group too small are inserted again.
///
/// Computes everything in `P` (any integer or float): the heuristics compare the mean sizes of the boxes, which
/// can't overflow when the boxes don't. The entities with a coordinate not finite (a NaN, an
/// infinity) are checked by every query. Like for [`SpatialEntitiesOf::bounding_box`], the rectangle around every
/// entity must fit in `P`.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeROf<Policy = SpatialTreeRPolicyConst>(PhantomData<Policy>);


// TODO : make a new kind of R tree: TreeRAdapative. It's an TreeR, but for each rectangle, it's another SpatialIndex

/// A [`SpatialTreeROf`] with nodes of `MAX_CHILDREN` children at most: a constant.
pub type SpatialTreeR<const MAX_CHILDREN: usize = 8> = SpatialTreeROf<SpatialTreeRPolicyConst<MAX_CHILDREN>>;
/// A [`SpatialTreeROf`] with a limit chosen at runtime: give it with [`SpatialEntitiesOf::with_index`] (or change it
/// with [`SpatialEntitiesOf::set_index`]), `8` children by default.
pub type SpatialTreeRRuntime = SpatialTreeROf<SpatialTreeRPolicyRuntime>;

impl<Policy: SpatialTreeRPolicy> SpatialAcceleration for SpatialTreeROf<Policy> {
    type Index<P, const N: usize>
        = TreeRIndex<P, N, Policy>
    where
        P: Number;
}

/// How many children a node of a [`SpatialTreeROf`] has.
pub trait SpatialTreeRPolicy: Clone + Default + fmt::Debug {
    /// A node with more children is split. At least `2` is used.
    fn max_children(&self) -> usize;
}

/// Nodes of `MAX_CHILDREN` children at most: a constant, taking no memory.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeRPolicyConst<const MAX_CHILDREN: usize = 8>;

impl<const MAX_CHILDREN: usize> SpatialTreeRPolicy for SpatialTreeRPolicyConst<MAX_CHILDREN> {
    fn max_children(&self) -> usize {
        MAX_CHILDREN
    }
}

/// A limit chosen at runtime: `8` children by default.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeRPolicyRuntime {
    max_children: usize,
}

impl SpatialTreeRPolicyRuntime {
    pub const fn new(max_children: usize) -> Self {
        Self { max_children }
    }
}
impl Default for SpatialTreeRPolicyRuntime {
    fn default() -> Self {
        Self::new(8)
    }
}
impl SpatialTreeRPolicy for SpatialTreeRPolicyRuntime {
    fn max_children(&self) -> usize {
        self.max_children
    }
}

/// Every coordinate, and the end, is finite (the end can overflow to an infinity). Always true for an integer.
fn is_finite<P: Number, const N: usize>(rect: &Rectangle<P, N>) -> bool {
    rect.is_finite() && (rect.pos + rect.size).is_finite()
}

/// The rectangle containing both, as [`contains`] checks it: grown when a float rounds its end below the end of `a`
/// or `b`. Both are finite.
fn cover<P: Number, const N: usize>(a: &Rectangle<P, N>, b: &Rectangle<P, N>) -> Rectangle<P, N> {
    let mut rect = rect_union(*a, *b);
    for axis in 0..N {
        let (a_end, b_end) = (a.pos[axis] + a.size[axis], b.pos[axis] + b.size[axis]);
        let end = if b_end > a_end { b_end } else { a_end };
        // Exact for an integer: never grown.
        if rect.pos[axis] + rect.size[axis] >= end {
            continue;
        }
        let mut step = end - (rect.pos[axis] + rect.size[axis]);
        // A few steps, each twice as big, at most: the first one is a rounding error.
        for _ in 0..64 {
            if rect.pos[axis] + rect.size[axis] >= end {
                break;
            }
            rect.size[axis] += step;
            step += step;
        }
    }
    rect
}

/// The rectangle containing all of them. Not empty.
fn cover_all<P: Number, const N: usize>(mut rects: impl Iterator<Item = Rectangle<P, N>>) -> Rectangle<P, N> {
    let first = rects.next().expect("a node is not empty");
    rects.fold(first, |cover_rect, rect| cover(&cover_rect, &rect))
}

/// The mean size of the rectangle on its axes (rounded down for an integer), in `P`: only to choose where to put an
/// entity. Unlike the area, never bigger than the rectangle (no overflow), and not `0` for a flat rectangle.
fn mean_size<P: Number, const N: usize>(rect: &Rectangle<P, N>) -> P {
    let n = (0..N).fold(P::ZERO, |n, _| n + P::ONE);
    let size = |axis: usize| if rect.size[axis] > P::ZERO { rect.size[axis] } else { P::ZERO };
    let mean = (0..N).fold(P::ZERO, |mean, axis| mean + size(axis) / n);
    if has_fraction::<P>() {
        mean
    } else {
        // The remainders lost by the integer divisions: `floor(sum / n)` exactly.
        mean + (0..N).fold(P::ZERO, |rest, axis| rest + size(axis) % n) / n
    }
}

/// How much `rect` grows to contain `other`. Never negative for an integer: the cover contains `rect`.
fn enlargement<P: Number, const N: usize>(rect: &Rectangle<P, N>, other: &Rectangle<P, N>) -> P {
    let (grown, size) = (mean_size(&cover(rect, other)), mean_size(rect));
    if grown > size { grown - size } else { P::ZERO }
}

/// `|a - b|`, even for an unsigned integer.
fn distance<P: Number>(a: P, b: P) -> P {
    if a > b { a - b } else { b - a }
}

/// A node of the tree, with the bounding box of its children. Every leaf is at the same depth.
#[derive(Clone, Debug)]
struct Node<P, const N: usize> {
    rect: Rectangle<P, N>,
    children: Children<P, N>,
}

#[derive(Clone, Debug)]
enum Children<P, const N: usize> {
    Leaf(Vec<(usize, Rectangle<P, N>)>),
    Inner(Vec<Node<P, N>>),
}

/// Splits the items (more than `2 * min`) in two groups of at least `min`: Guttman's quadratic split.
fn split<T, P: Number, const N: usize>(mut items: Vec<T>, rect_of: impl Fn(&T) -> Rectangle<P, N>, min: usize) -> (Vec<T>, Vec<T>) {
    // The two seeds: the pair wasting the most space together (how much the cover is bigger than both).
    let (mut first, mut second, mut waste) = (0, 1, None);
    for i in 0..items.len() {
        for j in i + 1..items.len() {
            let (a, b) = (rect_of(&items[i]), rect_of(&items[j]));
            let (grown, a_size, b_size) = (mean_size(&cover(&a, &b)), mean_size(&a), mean_size(&b));
            let wasted = grown - a_size;
            let pair_waste = if wasted > b_size { wasted - b_size } else { P::ZERO };
            if waste.is_none_or(|waste| pair_waste > waste) {
                (first, second, waste) = (i, j, Some(pair_waste));
            }
        }
    }
    // `second` first: it is after `first`, which stays in place.
    let b_seed = items.swap_remove(second);
    let a_seed = items.swap_remove(first);
    let (mut a_rect, mut b_rect) = (rect_of(&a_seed), rect_of(&b_seed));
    let (mut a, mut b) = (vec![a_seed], vec![b_seed]);

    while !items.is_empty() {
        // A group needing every item left to have `min`.
        if a.len() + items.len() <= min {
            a.append(&mut items);
            break;
        }
        if b.len() + items.len() <= min {
            b.append(&mut items);
            break;
        }
        // The item preferring a group the most.
        let (mut next, mut preference) = (0, None);
        for (i, item) in items.iter().enumerate() {
            let rect = rect_of(item);
            let difference = distance(enlargement(&a_rect, &rect), enlargement(&b_rect, &rect));
            if preference.is_none_or(|preference| difference > preference) {
                (next, preference) = (i, Some(difference));
            }
        }
        let item = items.swap_remove(next);
        let rect = rect_of(&item);
        let (a_growth, b_growth) = (enlargement(&a_rect, &rect), enlargement(&b_rect, &rect));
        let to_a = a_growth < b_growth || (a_growth == b_growth && (mean_size(&a_rect), a.len()) <= (mean_size(&b_rect), b.len()));
        if to_a {
            a_rect = cover(&a_rect, &rect);
            a.push(item);
        } else {
            b_rect = cover(&b_rect, &rect);
            b.push(item);
        }
    }
    (a, b)
}

impl<P: Number, const N: usize> Node<P, N> {
    fn leaf(slot: usize, rect: Rectangle<P, N>) -> Self {
        Self {
            rect,
            children: Children::Leaf(vec![(slot, rect)]),
        }
    }

    fn len(&self) -> usize {
        match &self.children {
            Children::Leaf(entities) => entities.len(),
            Children::Inner(nodes) => nodes.len(),
        }
    }

    /// The bounding box of the children, computed again. Not empty.
    fn fit(&mut self) {
        self.rect = match &self.children {
            Children::Leaf(entities) => cover_all(entities.iter().map(|(_, rect)| *rect)),
            Children::Inner(nodes) => cover_all(nodes.iter().map(|node| node.rect)),
        };
    }

    /// Inserts in the leaf growing the least. Returns the new sibling of this node when it was split.
    fn insert(&mut self, slot: usize, rect: Rectangle<P, N>, max: usize, min: usize) -> Option<Node<P, N>> {
        self.rect = cover(&self.rect, &rect);
        let sibling = match &mut self.children {
            Children::Leaf(entities) => {
                entities.push((slot, rect));
                if entities.len() <= max {
                    return None;
                }
                let (kept, moved) = split(std::mem::take(entities), |(_, rect)| *rect, min);
                *entities = kept;
                Node {
                    rect: cover_all(moved.iter().map(|(_, rect)| *rect)),
                    children: Children::Leaf(moved),
                }
            }
            Children::Inner(nodes) => {
                let chosen = Self::choose(nodes, &rect);
                let Some(new) = nodes[chosen].insert(slot, rect, max, min) else {
                    return None;
                };
                nodes.push(new);
                if nodes.len() <= max {
                    return None;
                }
                let (kept, moved) = split(std::mem::take(nodes), |node| node.rect, min);
                *nodes = kept;
                Node {
                    rect: cover_all(moved.iter().map(|node| node.rect)),
                    children: Children::Inner(moved),
                }
            }
        };
        self.fit();
        Some(sibling)
    }

    /// The child growing the least to contain `rect`, then the smallest.
    fn choose(nodes: &[Node<P, N>], rect: &Rectangle<P, N>) -> usize {
        let mut best: Option<(usize, P, P)> = None;
        for (i, node) in nodes.iter().enumerate() {
            let (growth, size) = (enlargement(&node.rect, rect), mean_size(&node.rect));
            if best.is_none_or(|(_, best_growth, best_size)| growth < best_growth || (growth == best_growth && size < best_size)) {
                best = Some((i, growth, size));
            }
        }
        best.map_or(0, |(i, _, _)| i)
    }

    /// Removes the entity, looking only in the nodes containing `rect` (or in every node, without it).
    /// The children left with less than `min` are removed, their entities put in `orphans`. `false` when not found.
    fn remove(&mut self, slot: usize, rect: Option<&Rectangle<P, N>>, min: usize, orphans: &mut Vec<(usize, Rectangle<P, N>)>) -> bool {
        match &mut self.children {
            Children::Leaf(entities) => match entities.iter().position(|(s, _)| *s == slot) {
                Some(index) => {
                    entities.swap_remove(index);
                }
                None => return false,
            },
            Children::Inner(nodes) => {
                let found = nodes.iter_mut().position(|node| rect.is_none_or(|rect| contains(&node.rect, rect)) && node.remove(slot, rect, min, orphans));
                let Some(index) = found else {
                    return false;
                };
                if nodes[index].len() < min {
                    nodes.swap_remove(index).drain_into(orphans);
                }
            }
        }
        if self.len() > 0 {
            self.fit();
        }
        true
    }

    /// `work` counts the nodes and the entities compared with `rect`.
    fn query(&self, rect: &Rectangle<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        *work += 1;
        if !overlaps(&self.rect, rect) {
            return;
        }
        match &self.children {
            Children::Leaf(entities) => {
                *work += entities.len();
                for (slot, entity) in entities {
                    if overlaps(entity, rect) {
                        candidate(*slot);
                    }
                }
            }
            Children::Inner(nodes) => nodes.iter().for_each(|node| node.query(rect, candidate, work)),
        }
    }

    fn for_each_box(&self, depth: usize, f: &mut impl FnMut(&Rectangle<P, N>, usize, usize)) {
        match &self.children {
            Children::Leaf(entities) => f(&self.rect, depth, entities.len()),
            Children::Inner(nodes) => {
                f(&self.rect, depth, 0);
                nodes.iter().for_each(|node| node.for_each_box(depth + 1, f));
            }
        }
    }

    /// Moves every entity of the node into `entities`.
    fn drain_into(self, entities: &mut Vec<(usize, Rectangle<P, N>)>) {
        match self.children {
            Children::Leaf(leaf) => entities.extend(leaf),
            Children::Inner(nodes) => nodes.into_iter().for_each(|node| node.drain_into(entities)),
        }
    }
}

/// The [`SpatialIndex`] of [`SpatialTreeROf`].
#[derive(Clone)]
pub struct TreeRIndex<P, const N: usize, Policy = SpatialTreeRPolicyConst> {
    policy: Policy,
    root: Option<Node<P, N>>,
    /// The entities with a coordinate not finite: checked by every query.
    outside: Vec<usize>,
}

impl<P: Number, const N: usize, Policy: SpatialTreeRPolicy> TreeRIndex<P, N, Policy> {
    /// An empty index, with this policy.
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            root: None,
            outside: Vec::new(),
        }
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// The children of a node: at least 2.
    fn max(&self) -> usize {
        Ord::max(self.policy.max_children(), 2)
    }
    /// A node with less children is removed, and its entities inserted again.
    fn min(&self) -> usize {
        Ord::max(self.max() / 3, 1)
    }

    /// Every node of the tree, each parent before its children: its bounding box, its depth (`0` for the root), and
    /// its number of entities (`0` for a node that is not a leaf). To debug or draw it.
    pub fn for_each_box(&self, mut f: impl FnMut(&Rectangle<P, N>, usize, usize)) {
        if let Some(root) = &self.root {
            root.for_each_box(0, &mut f);
        }
    }
    /// The number of entities with a coordinate not finite: checked by every query.
    pub fn outside_len(&self) -> usize {
        self.outside.len()
    }

    /// The work of a query: the nodes and the entities compared with it, and the ones checked by every query.
    pub(crate) fn query_work(&self, rect: Rectangle<P, N>) -> usize {
        let mut work = 0;
        self.query_with(rect, &mut |_| {}, &mut work);
        work
    }

    fn query_with(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        // Every one: their coordinates can't be compared, the spatial checks them.
        *work += self.outside.len();
        for &slot in &self.outside {
            candidate(slot);
        }
        if let Some(root) = &self.root {
            root.query(&rect, candidate, work);
        }
    }
}

impl<P, const N: usize, Policy: Default> Default for TreeRIndex<P, N, Policy> {
    fn default() -> Self {
        Self {
            policy: Policy::default(),
            root: None,
            outside: Vec::new(),
        }
    }
}
impl<P: fmt::Debug, const N: usize, Policy: fmt::Debug> fmt::Debug for TreeRIndex<P, N, Policy> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeRIndex")
            .field("policy", &self.policy)
            .field("root", &self.root.as_ref().map(|root| &root.rect))
            .field("outside", &self.outside.len())
            .finish()
    }
}

impl<P, const N: usize, Policy> SpatialIndexInsert<usize, P, N> for TreeRIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeRPolicy,
{
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if !is_finite(&rect) {
            self.outside.push(slot);
            return;
        }
        let (max, min) = (self.max(), self.min());
        let Some(root) = &mut self.root else {
            self.root = Some(Node::leaf(slot, rect));
            return;
        };
        if let Some(sibling) = root.insert(slot, rect, max, min) {
            // The root was split: a new root above both halves.
            let old = self.root.take().expect("the root was just split");
            self.root = Some(Node {
                rect: cover(&old.rect, &sibling.rect),
                children: Children::Inner(vec![old, sibling]),
            });
        }
    }
}
impl<P, const N: usize, Policy> SpatialIndexRemove<usize, P, N> for TreeRIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeRPolicy,
{
    fn remove<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if let Some(index) = self.outside.iter().position(|s| *s == slot) {
            self.outside.swap_remove(index);
            return;
        }
        let min = self.min();
        let Some(root) = &mut self.root else {
            return;
        };
        let mut orphans = Vec::new();
        // Not where its rectangle leads (rounded differently): looked for everywhere.
        if !root.remove(slot, Some(&rect), min, &mut orphans) && !root.remove(slot, None, min, &mut orphans) {
            return;
        }
        // A root with a single child is replaced by it, an empty one removed.
        loop {
            let Some(root) = &mut self.root else { break };
            match &mut root.children {
                Children::Inner(nodes) if nodes.len() == 1 => *root = nodes.pop().expect("one node"),
                Children::Inner(nodes) if nodes.is_empty() => self.root = None,
                Children::Leaf(entities) if entities.is_empty() => self.root = None,
                _ => break,
            }
        }
        for (slot, rect) in orphans {
            self.insert(slot, rect);
        }
    }
}
impl<P, const N: usize, Policy> SpatialIndexMove<usize, P, N> for TreeRIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeRPolicy,
{
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        self.remove(slot, old);
        self.insert(slot, new);
    }
}
impl<P, const N: usize, Policy> Clear for TreeRIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeRPolicy,
{
    fn clear(&mut self) {
        self.root = None;
        self.outside.clear();
    }
}
impl<P, const N: usize, Policy> SpatialIndexQuery<usize, P, N> for TreeRIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeRPolicy,
{
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        let mut slots = Vec::new();
        self.query_with(rect, &mut |slot| slots.push(slot), &mut 0);
        slots.into_iter()
    }
}
