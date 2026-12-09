//! [`SpatialTreeKDOf`]: a k-d tree, each box split in 2 at the median entity along one axis, the axes in turn,
//! with a limit that is a constant ([`SpatialTreeKD`]) or a value ([`SpatialTreeKDRuntime`]).
use super::*;

/// A k-d tree: the entities are sorted along the first axis and split in 2 halves at the median one, each half along
/// the next axis, and so on, until a box holds at most [`SpatialTreeKDPolicy::max_entities`] entities. Every box is
/// the bounding box of its entities: a query only checks the boxes it touches.
///
/// Balanced whatever the spread of the entities, with 2 children per box whatever `N`: good for many entities that
/// mostly stay in place (a level, a static scenery...), in any dimension. `Policy` gives the limit: a constant
/// ([`SpatialTreeKDPolicyConst`]) or a value chosen at runtime ([`SpatialTreeKDPolicyRuntime`]).
///
/// The tree is built at once: an entity inserted (or moved) after it is checked by every query, and a removed one
/// is only marked. Once there are enough of them, the whole tree is built again (`O(n log n)`): many moves every
/// frame make it rebuild often, prefer a [`SpatialTreeR`] or a [`SpatialHashGrid`] for them.
///
/// Only compares the coordinates: no overflow, for any [`Number`].
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeKDOf<Policy = SpatialTreeKDPolicyConst>(PhantomData<Policy>);

/// A [`SpatialTreeKDOf`] with at most `MAX_ENTITIES` entities per leaf: a constant.
pub type SpatialTreeKD<const MAX_ENTITIES: usize = 8> = SpatialTreeKDOf<SpatialTreeKDPolicyConst<MAX_ENTITIES>>;
/// A [`SpatialTreeKDOf`] with a limit chosen at runtime: give it with [`SpatialEntitiesOf::with_index`] (or change it
/// with [`SpatialEntitiesOf::set_index`]), `8` entities by default.
pub type SpatialTreeKDRuntime = SpatialTreeKDOf<SpatialTreeKDPolicyRuntime>;

impl<Policy: SpatialTreeKDPolicy> SpatialAcceleration for SpatialTreeKDOf<Policy> {
    type Index<P, const N: usize>
        = TreeKDIndex<P, N, Policy>
    where
        P: Number;
}

/// When a box of a [`SpatialTreeKDOf`] is split.
pub trait SpatialTreeKDPolicy: Clone + Default + fmt::Debug {
    /// A box holding more entities is split (at least `1`).
    fn max_entities(&self) -> usize;
}

/// At most `MAX_ENTITIES` entities per leaf: a constant, taking no memory.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeKDPolicyConst<const MAX_ENTITIES: usize = 8>;

impl<const MAX_ENTITIES: usize> SpatialTreeKDPolicy for SpatialTreeKDPolicyConst<MAX_ENTITIES> {
    fn max_entities(&self) -> usize {
        MAX_ENTITIES
    }
}

/// A limit chosen at runtime: `8` entities by default.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeKDPolicyRuntime {
    max_entities: usize,
}

impl SpatialTreeKDPolicyRuntime {
    pub const fn new(max_entities: usize) -> Self {
        Self { max_entities }
    }
}
impl Default for SpatialTreeKDPolicyRuntime {
    fn default() -> Self {
        Self::new(8)
    }
}
impl SpatialTreeKDPolicy for SpatialTreeKDPolicyRuntime {
    fn max_entities(&self) -> usize {
        self.max_entities
    }
}

/// A box of the tree: the bounding box of the entities `start..end` of [`TreeKDIndex::entities`], and its 2 children
/// (indices in [`TreeKDIndex::nodes`]) or none for a leaf.
#[derive(Clone, Debug)]
struct Node<P, const N: usize> {
    rect: Rectangle<P, N>,
    start: usize,
    end: usize,
    children: Option<(usize, usize)>,
}

/// An entity of the tree: `None` once removed, until the tree is built again.
type Entry<P, const N: usize> = Option<(usize, Rectangle<P, N>)>;

/// The [`SpatialIndex`] of [`SpatialTreeKDOf`].
#[derive(Clone)]
pub struct TreeKDIndex<P, const N: usize, Policy = SpatialTreeKDPolicyConst> {
    policy: Policy,
    /// The entities of the tree, in the order of its leaves.
    entities: Vec<Entry<P, N>>,
    /// The boxes of the tree, the root first.
    nodes: Vec<Node<P, N>>,
    /// The entities inserted since the tree was built, and the ones that can't be placed (a NaN...): checked by every query.
    outside: Vec<(usize, Rectangle<P, N>)>,
    /// The entities that stayed outside the last time the tree was built.
    unplaceable: usize,
    /// The entities of the tree marked removed.
    removed: usize,
    len: usize,
}

/// `a < b` along the axis, the incomparable ones (a NaN) equal.
fn compare<P: Number, const N: usize>(a: &Rectangle<P, N>, b: &Rectangle<P, N>, axis: usize) -> Ordering {
    a.pos[axis].partial_cmp(&b.pos[axis]).unwrap_or(Ordering::Equal)
}

impl<P: Number, const N: usize, Policy: SpatialTreeKDPolicy> TreeKDIndex<P, N, Policy> {
    /// An empty index, with this policy.
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            entities: Vec::new(),
            nodes: Vec::new(),
            outside: Vec::new(),
            unplaceable: 0,
            removed: 0,
            len: 0,
        }
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// Every box of the tree, each parent before its children: its rectangle, its depth (`0` for the root), and the
    /// number of entities it holds (`0` for a box with children: only a leaf holds entities). To debug or draw it.
    pub fn for_each_box(&self, mut f: impl FnMut(&Rectangle<P, N>, usize, usize)) {
        if !self.nodes.is_empty() {
            self.for_each_box_from(0, 0, &mut f);
        }
    }
    fn for_each_box_from(&self, node: usize, depth: usize, f: &mut impl FnMut(&Rectangle<P, N>, usize, usize)) {
        let n = &self.nodes[node];
        let count = if n.children.is_some() { 0 } else { self.entities[n.start..n.end].iter().flatten().count() };
        f(&n.rect, depth, count);
        if let Some((left, right)) = n.children {
            self.for_each_box_from(left, depth + 1, f);
            self.for_each_box_from(right, depth + 1, f);
        }
    }

    /// The number of entities outside the tree: checked by every query, until the tree is built again.
    pub fn outside_len(&self) -> usize {
        self.outside.len()
    }

    fn query_with(&self, rect: Rectangle<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        // Every one: some can't be compared (a NaN coordinate), the spatial checks them.
        *work += self.outside.len();
        for &(slot, _) in &self.outside {
            candidate(slot);
        }
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = vec![0];
        while let Some(node) = stack.pop() {
            let node = &self.nodes[node];
            *work += 1;
            if !overlaps(&node.rect, &rect) {
                continue;
            }
            match node.children {
                Some((left, right)) => stack.extend([left, right]),
                None => {
                    *work += node.end - node.start;
                    for &(slot, entity) in self.entities[node.start..node.end].iter().flatten() {
                        if overlaps(&entity, &rect) {
                            candidate(slot);
                        }
                    }
                }
            }
        }
    }

    /// Marks the entity removed in the leaf where its rectangle leads, else in any leaf. `false` when it is not there.
    fn remove_in_tree(&mut self, slot: usize, rect: &Rectangle<P, N>) -> bool {
        let found = self.find_leaf_entry(slot, Some(rect)).or_else(|| self.find_leaf_entry(slot, None));
        match found {
            Some(index) => {
                self.entities[index] = None;
                self.removed += 1;
                true
            }
            None => false,
        }
    }
    /// The index in `entities` of the entity, looking only in the boxes containing `rect` when given.
    fn find_leaf_entry(&self, slot: usize, rect: Option<&Rectangle<P, N>>) -> Option<usize> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut stack = vec![0];
        while let Some(node) = stack.pop() {
            let node = &self.nodes[node];
            if rect.is_some_and(|rect| !contains(&node.rect, rect)) {
                continue;
            }
            match node.children {
                Some((left, right)) => stack.extend([left, right]),
                None => {
                    if let Some(offset) = self.entities[node.start..node.end].iter().position(|entry| entry.is_some_and(|(s, _)| s == slot)) {
                        return Some(node.start + offset);
                    }
                }
            }
        }
        None
    }

    /// Builds the tree again with every entity. Only comparisons: no overflow.
    fn rebuild(&mut self) {
        let mut entities: Vec<(usize, Rectangle<P, N>)> = self.entities.drain(..).flatten().collect();
        entities.append(&mut self.outside);
        // A rectangle not containing itself (a NaN coordinate) stays outside.
        let (placeable, unplaceable): (Vec<_>, Vec<_>) = entities.into_iter().partition(|(_, rect)| contains(rect, rect));
        self.outside = unplaceable;
        self.unplaceable = self.outside.len();
        self.removed = 0;
        self.nodes.clear();

        let mut placeable = placeable;
        if !placeable.is_empty() {
            self.nodes.push(Node { rect: placeable[0].1, start: 0, end: 0, children: None });
            self.build(0, &mut placeable, 0, 0);
        }
        self.entities = placeable.into_iter().map(Some).collect();
    }

    /// Fills the node `node` with the entities, the first one at `start` in `entities`, split along `axis`.
    fn build(&mut self, node: usize, entities: &mut [(usize, Rectangle<P, N>)], start: usize, axis: usize) {
        let rect = entities.iter().map(|(_, rect)| *rect).reduce(rect_union).expect("a box has entities");
        let end = start + entities.len();
        self.nodes[node] = Node { rect, start, end, children: None };
        if entities.len() <= Ord::max(self.policy.max_entities(), 1) {
            return;
        }
        let middle = entities.len() / 2;
        entities.select_nth_unstable_by(middle, |(_, a), (_, b)| compare(a, b, axis));
        let (low, high) = entities.split_at_mut(middle);
        let next_axis = if N == 0 { 0 } else { (axis + 1) % N };
        let left = self.nodes.len();
        self.nodes.push(Node { rect, start, end: start, children: None });
        let right = self.nodes.len();
        self.nodes.push(Node { rect, start, end: start, children: None });
        self.nodes[node].children = Some((left, right));
        self.build(left, low, start, next_axis);
        self.build(right, high, start + middle, next_axis);
    }

    /// Enough entities outside or removed: the tree is built again.
    fn rebuild_if_needed(&mut self) {
        let waste = self.outside.len() - self.unplaceable + self.removed;
        if waste > Ord::max(self.policy.max_entities(), self.len / 4) {
            self.rebuild();
        }
    }
}

impl<P, const N: usize, Policy: Default> Default for TreeKDIndex<P, N, Policy> {
    fn default() -> Self {
        Self {
            policy: Policy::default(),
            entities: Vec::new(),
            nodes: Vec::new(),
            outside: Vec::new(),
            unplaceable: 0,
            removed: 0,
            len: 0,
        }
    }
}
impl<P: fmt::Debug, const N: usize, Policy: fmt::Debug> fmt::Debug for TreeKDIndex<P, N, Policy> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeKDIndex")
            .field("policy", &self.policy)
            .field("root", &self.nodes.first().map(|root| &root.rect))
            .field("boxes", &self.nodes.len())
            .field("outside", &self.outside.len())
            .field("len", &self.len)
            .finish()
    }
}

impl<P, const N: usize, Policy> SpatialIndexInsert<usize, P, N> for TreeKDIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeKDPolicy,
{
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        self.outside.push((slot, rect.rect()));
        self.len += 1;
        self.rebuild_if_needed();
    }
}
impl<P, const N: usize, Policy> SpatialIndexRemove<usize, P, N> for TreeKDIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeKDPolicy,
{
    fn remove<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if let Some(index) = self.outside.iter().position(|(s, _)| *s == slot) {
            self.outside.swap_remove(index);
            self.unplaceable = Ord::min(self.unplaceable, self.outside.len());
            self.len -= 1;
        } else if self.remove_in_tree(slot, &rect) {
            self.len -= 1;
            self.rebuild_if_needed();
        }
    }
}
impl<P, const N: usize, Policy> SpatialIndexMove<usize, P, N> for TreeKDIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeKDPolicy,
{
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        self.remove(slot, old);
        self.insert(slot, new);
    }
}
impl<P, const N: usize, Policy> Clear for TreeKDIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeKDPolicy,
{
    fn clear(&mut self) {
        // Keeps the policy and the allocations.
        self.entities.clear();
        self.nodes.clear();
        self.outside.clear();
        self.unplaceable = 0;
        self.removed = 0;
        self.len = 0;
    }
}
impl<P, const N: usize, Policy> SpatialIndexQuery<usize, P, N> for TreeKDIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeKDPolicy,
{
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        let mut slots = Vec::new();
        self.query_with(rect, &mut |slot| slots.push(slot), &mut 0);
        slots.into_iter()
    }
}
