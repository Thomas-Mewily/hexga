//! [`SpatialTreeBiOf`]: a tree of boxes each split in 2 on every axis, so in `2^N` children (an orthtree: a quadtree
//! in 2D, an octree in 3D...), with limits that are constants ([`SpatialTreeBi`]) or values ([`SpatialTreeBiRuntime`]).
use super::*;

/// Splits the space in a tree of boxes: a box holding more than [`SpatialTreeBiPolicy::max_entities`] entities is split
/// in 2 on every axis, so in `2^N` equal children (an orthtree: a quadtree in 2D, an octree in 3D...), until
/// [`SpatialTreeBiPolicy::max_depth`]. A query only checks the boxes it touches. `Policy` gives the limits: constants
/// ([`SpatialTreeBiPolicyConst`]) or values chosen at runtime ([`SpatialTreeBiPolicyRuntime`]).
///
/// An entity is stored in the smallest box containing it: good for entities of very different sizes, or spread
/// unevenly. The root is the bounding box of the entities: the entities outside of it are checked by every query,
/// until there are enough of them to build the tree again around every entity.
///
/// An entity crossing the middle of a big box stays in it, and is checked by every query touching that box.
/// A box has `2^N` children: keep `N` small.
///
/// Computes in `P`: the rectangle around every entity must fit in it (its size can't overflow, like for
/// [`SpatialEntitiesOf::bounding_box`]). For a signed integer, the entities must be within half of its range.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeBiOf<Policy = SpatialTreeBiPolicyConst>(PhantomData<Policy>);

/// A [`SpatialTreeBiOf`] splitting a box holding more than `MAX_ENTITIES` entities, until `MAX_DEPTH`: constants.
pub type SpatialTreeBi<const MAX_ENTITIES: usize = 8, const MAX_DEPTH: usize = 16> = SpatialTreeBiOf<SpatialTreeBiPolicyConst<MAX_ENTITIES, MAX_DEPTH>>;
/// A [`SpatialTreeBiOf`] with limits chosen at runtime: give them with [`SpatialEntitiesOf::with_index`] (or change
/// them with [`SpatialEntitiesOf::set_index`]), `8` entities and a depth of `16` by default.
pub type SpatialTreeBiRuntime = SpatialTreeBiOf<SpatialTreeBiPolicyRuntime>;

impl<Policy: SpatialTreeBiPolicy> SpatialAcceleration for SpatialTreeBiOf<Policy> {
    type Index<P, const N: usize>
        = TreeBiIndex<P, N, Policy>
    where
        P: Number;
}

/// When a box of a [`SpatialTreeBiOf`] is split.
pub trait SpatialTreeBiPolicy: Clone + Default + fmt::Debug {
    /// A box holding more entities is split.
    fn max_entities(&self) -> usize;
    /// The depth of the deepest boxes (the root is at `0`): they are never split.
    fn max_depth(&self) -> usize;
    /// The tree is built again, its root around every entity, when more entities than this are outside of the
    /// root (they are checked by every query). `len` is the number of entities. By default: [`Self::max_entities`],
    /// or a quarter of the entities if more.
    fn max_outside(&self, _len: usize) -> usize {
        4 * self.max_entities()
        //Ord::max(self.max_entities(), len / 128)
    }
}

/// Splits a box holding more than `MAX_ENTITIES` entities, until `MAX_DEPTH`: constants, taking no memory.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeBiPolicyConst<const MAX_ENTITIES: usize = 8, const MAX_DEPTH: usize = 16>;

impl<const MAX_ENTITIES: usize, const MAX_DEPTH: usize> SpatialTreeBiPolicy for SpatialTreeBiPolicyConst<MAX_ENTITIES, MAX_DEPTH> {
    fn max_entities(&self) -> usize {
        MAX_ENTITIES
    }
    fn max_depth(&self) -> usize {
        MAX_DEPTH
    }
}

/// Limits chosen at runtime: `8` entities and a depth of `16` by default.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialTreeBiPolicyRuntime {
    /// A box holding more entities than this is split in `2^N` children (unless it is already at `max_depth`).
    /// Smaller: a deeper tree, fewer entities compared per box, but more boxes to visit and more memory.
    max_entities: usize,
    /// The depth of the deepest boxes (the root is at `0`): they are never split, even when holding more than
    /// `max_entities`. It bounds the size of the tree (up to `2^N` times more boxes per level).
    max_depth: usize,
    /// When more entities than this are outside of the root, the tree is built again around every entity.
    /// `None`: [`SpatialTreeBiPolicy::max_outside`] default.
    max_outside: Option<usize>,
}

impl SpatialTreeBiPolicyRuntime {
    pub const fn new(max_entities: usize, max_depth: usize) -> Self {
        Self {
            max_entities,
            max_depth,
            max_outside: None,
        }
    }
    /// Builds the tree again when more than `max_outside` entities are outside of the root, whatever the number
    /// of entities (see [`SpatialTreeBiPolicy::max_outside`] for the default).
    pub const fn with_max_outside(mut self, max_outside: usize) -> Self {
        self.max_outside = Some(max_outside);
        self
    }
}
impl Default for SpatialTreeBiPolicyRuntime {
    fn default() -> Self {
        Self::new(8, 16)
    }
}
impl SpatialTreeBiPolicy for SpatialTreeBiPolicyRuntime {
    fn max_entities(&self) -> usize {
        self.max_entities
    }
    fn max_depth(&self) -> usize {
        self.max_depth
    }
    fn max_outside(&self, len: usize) -> usize {
        self.max_outside.unwrap_or_else(|| Ord::max(self.max_entities, len / 4))
    }
}

/// The middle of `min` and `max`, without overflowing for an integer.
fn middle<P: Number>(min: P, max: P) -> P {
    let two = P::TWO;
    let half = min / two + max / two;
    if has_fraction::<P>() {
        half
    } else {
        // The remainders lost by the integer divisions.
        half + (min % two + max % two) / two
    }
}

/// The child `index` of the box: the bit `axis` of `index` chooses the upper half of this axis.
fn child<P: Number, const N: usize>(rect: &RectOf<P, N>, index: usize) -> RectOf<P, N> {
    let mut child = *rect;
    for axis in 0..N {
        let (min, max) = (rect.pos[axis], rect.pos[axis] + rect.size[axis]);
        let middle = middle(min, max);
        if index >> axis & 1 == 1 {
            child.pos[axis] = middle;
            child.size[axis] = max - middle;
        } else {
            child.size[axis] = middle - min;
        }
    }
    child
}

/// A box of the tree: the entities it contains that no child contains, and no children or `2^N`.
///
/// An entity is contained by every box on its path from the root (a child is not always inside its parent once
/// a float is rounded): a box not touching a query has no entity touching it.
#[derive(Clone, Debug)]
struct Node<P, const N: usize> {
    rect: RectOf<P, N>,
    entities: Vec<(usize, RectOf<P, N>)>,
    children: Vec<Node<P, N>>,
}

impl<P: Number, const N: usize> Node<P, N> {
    const CHILDREN: usize = 1 << N;

    fn new(rect: RectOf<P, N>) -> Self {
        Self {
            rect,
            entities: Vec::new(),
            children: Vec::new(),
        }
    }

    /// The first child containing the rectangle: an entity always goes down the same path.
    fn child_containing(&mut self, rect: &RectOf<P, N>) -> Option<&mut Node<P, N>> {
        self.children.iter_mut().find(|child| contains(&child.rect, rect))
    }

    /// `rect` is inside the box. Stored in the deepest box containing it.
    fn insert(&mut self, slot: usize, rect: RectOf<P, N>, depth: usize, max_entities: usize, max_depth: usize) {
        if !self.children.is_empty() {
            match self.child_containing(&rect) {
                Some(child) => child.insert(slot, rect, depth + 1, max_entities, max_depth),
                None => self.entities.push((slot, rect)),
            }
            return;
        }
        self.entities.push((slot, rect));
        if self.entities.len() > max_entities && depth < max_depth {
            self.split();
        }
    }

    /// Creates the children, and moves down the entities they contain.
    fn split(&mut self) {
        self.children = (0..Self::CHILDREN).map(|index| Node::new(child(&self.rect, index))).collect();
        for (slot, rect) in std::mem::take(&mut self.entities) {
            match self.child_containing(&rect) {
                Some(child) => child.entities.push((slot, rect)),
                None => self.entities.push((slot, rect)),
            }
        }
    }

    /// Follows the path of an insertion. `false` when the entity is not there.
    fn remove(&mut self, slot: usize, rect: &RectOf<P, N>, max_entities: usize) -> bool {
        let in_child = self.child_containing(rect).is_some_and(|child| child.remove(slot, rect, max_entities));
        let removed = in_child || self.remove_here(slot);
        if removed {
            self.merge(max_entities);
        }
        removed
    }

    /// Looks for the entity in every box. `false` when the entity is not there.
    fn remove_anywhere(&mut self, slot: usize, max_entities: usize) -> bool {
        let removed = self.remove_here(slot) || self.children.iter_mut().any(|child| child.remove_anywhere(slot, max_entities));
        if removed {
            self.merge(max_entities);
        }
        removed
    }

    fn remove_here(&mut self, slot: usize) -> bool {
        match self.entities.iter().position(|(s, _)| *s == slot) {
            Some(index) => {
                self.entities.swap_remove(index);
                true
            }
            None => false,
        }
    }

    /// Removes the children when they have no children and all their entities fit in this box.
    fn merge(&mut self, max_entities: usize) {
        if self.children.is_empty() || self.children.iter().any(|child| !child.children.is_empty()) {
            return;
        }
        let count = self.entities.len() + self.children.iter().map(|child| child.entities.len()).sum::<usize>();
        if count <= max_entities {
            for child in std::mem::take(&mut self.children) {
                self.entities.extend(child.entities);
            }
        }
    }

    /// `work` counts the boxes and the entities compared with `rect`.
    fn query(&self, rect: &RectOf<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        *work += 1;
        if !overlaps(&self.rect, rect) {
            return;
        }
        *work += self.entities.len();
        for (slot, entity) in &self.entities {
            if overlaps(entity, rect) {
                candidate(*slot);
            }
        }
        for child in &self.children {
            child.query(rect, candidate, work);
        }
    }

    fn for_each_box(&self, depth: usize, f: &mut impl FnMut(&RectOf<P, N>, usize, usize)) {
        f(&self.rect, depth, self.entities.len());
        for child in &self.children {
            child.for_each_box(depth + 1, f);
        }
    }

    /// Moves every entity of the tree into `entities`.
    fn drain_into(self, entities: &mut Vec<(usize, RectOf<P, N>)>) {
        entities.extend(self.entities);
        for child in self.children {
            child.drain_into(entities);
        }
    }
}

/// The [`SpatialIndex`] of [`SpatialTreeBiOf`].
#[derive(Clone)]
pub struct TreeBiIndex<P, const N: usize, Policy = SpatialTreeBiPolicyConst> {
    policy: Policy,
    /// The bounding box of the entities when the tree was last built.
    root: Option<Node<P, N>>,
    /// The entities not inside the root: checked by every query.
    outside: Vec<(usize, RectOf<P, N>)>,
    /// The entities that stayed outside the last time the tree was built: they don't contain themselves (a NaN...).
    unplaceable: usize,
    len: usize,
}

impl<P: Number, const N: usize, Policy: SpatialTreeBiPolicy> TreeBiIndex<P, N, Policy> {
    /// An empty index, with this policy.
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            root: None,
            outside: Vec::new(),
            unplaceable: 0,
            len: 0,
        }
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    /// Every box of the tree, each parent before its children: its rectangle, its depth (`0` for the root), and the
    /// number of entities it holds (not counting the ones of its children). To debug or draw it.
    pub fn for_each_box(&self, mut f: impl FnMut(&RectOf<P, N>, usize, usize)) {
        if let Some(root) = &self.root {
            root.for_each_box(0, &mut f);
        }
    }
    /// The number of entities outside the root: checked by every query, until the tree is built again.
    pub fn outside_len(&self) -> usize {
        self.outside.len()
    }

    /// The work of a query: the boxes and the entities compared with it, and the ones checked by every query.
    pub(crate) fn query_work(&self, rect: RectOf<P, N>) -> usize {
        let mut work = 0;
        self.query_with(rect, &mut |_| {}, &mut work);
        work
    }

    fn query_with(&self, rect: RectOf<P, N>, candidate: &mut dyn FnMut(usize), work: &mut usize) {
        // Every one: some can't be compared (a NaN coordinate), the spatial checks them.
        *work += self.outside.len();
        for &(slot, _) in &self.outside {
            candidate(slot);
        }
        if let Some(root) = &self.root {
            root.query(&rect, candidate, work);
        }
    }

    /// Inside the root, or outside of it.
    fn place(&mut self, slot: usize, rect: RectOf<P, N>) {
        match &mut self.root {
            Some(root) if contains(&root.rect, &rect) => root.insert(slot, rect, 0, self.policy.max_entities(), self.policy.max_depth()),
            _ => self.outside.push((slot, rect)),
        }
    }

    /// Builds the tree again, its root around every entity. Only comparisons: no overflow.
    fn rebuild(&mut self) {
        let mut entities = std::mem::take(&mut self.outside);
        if let Some(root) = self.root.take() {
            root.drain_into(&mut entities);
        }
        // A rectangle not containing itself (a NaN coordinate) stays outside.
        let bounds = entities.iter().map(|(_, rect)| *rect).filter(|rect| contains(rect, rect)).reduce(rect_union);
        self.root = bounds.map(Node::new);
        for (slot, rect) in entities {
            self.place(slot, rect);
        }
        self.unplaceable = self.outside.len();
    }
}

impl<P, const N: usize, Policy: Default> Default for TreeBiIndex<P, N, Policy> {
    fn default() -> Self {
        Self {
            policy: Policy::default(),
            root: None,
            outside: Vec::new(),
            unplaceable: 0,
            len: 0,
        }
    }
}
impl<P: fmt::Debug, const N: usize, Policy: fmt::Debug> fmt::Debug for TreeBiIndex<P, N, Policy> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeBiIndex")
            .field("policy", &self.policy)
            .field("root", &self.root.as_ref().map(|root| &root.rect))
            .field("outside", &self.outside.len())
            .field("len", &self.len)
            .finish()
    }
}

impl<P, const N: usize, Policy> SpatialIndexInsert<usize, P, N> for TreeBiIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeBiPolicy,
{
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        self.len += 1;
        if self.root.is_none() {
            self.root = Some(Node::new(rect));
        }
        self.place(slot, rect);
        // Enough entities outside: they are checked by every query, so the tree is built again around them.
        if self.outside.len() > self.unplaceable + self.policy.max_outside(self.len) {
            self.rebuild();
        }
    }
}
impl<P, const N: usize, Policy> SpatialIndexRemove<usize, P, N> for TreeBiIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeBiPolicy,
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
            return;
        }
        if let Some(root) = &mut self.root
            // Not where its rectangle leads (rounded differently): looked for everywhere.
            && (root.remove(slot, &rect, self.policy.max_entities()) || root.remove_anywhere(slot, self.policy.max_entities()))
        {
            self.len -= 1;
        }
    }
}
impl<P, const N: usize, Policy> SpatialIndexMove<usize, P, N> for TreeBiIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeBiPolicy,
{
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        self.remove(slot, old);
        self.insert(slot, new);
    }
}
impl<P, const N: usize, Policy> Clear for TreeBiIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeBiPolicy,
{
    fn clear(&mut self) {
        // Keeps the policy and the allocation of `outside`.
        self.root = None;
        self.outside.clear();
        self.unplaceable = 0;
        self.len = 0;
    }
}
impl<P, const N: usize, Policy> SpatialIndexQuery<usize, P, N> for TreeBiIndex<P, N, Policy>
where
    P: Number,
    Policy: SpatialTreeBiPolicy,
{
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: RectOf<P, N>) -> impl Iterator<Item = usize> + 'a {
        let mut slots = Vec::new();
        self.query_with(rect, &mut |slot| slots.push(slot), &mut 0);
        slots.into_iter()
    }
}
