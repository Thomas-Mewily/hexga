//! [`SpatialAdaptive`]: chooses itself between a hash grid, a [`SpatialTreeBi`] and a [`SpatialTreeR`].
use super::*;

/// Chooses itself the best acceleration for the entities, between an [adaptive hash grid](SpatialHashGridAdaptive),
/// a [`SpatialTreeBi`] and a [`SpatialTreeR`] (the first one).
///
/// Every `EVERY` changes (an insertion, a removal, a move), or every as many changes as half the entities (the
/// most), the other ones are built, and each is given queries the size of some entities: the one doing the least work
/// (cells, nodes and entities looked at) is kept when it is clearly better (by 20%). Building them takes a time like
/// building the spatial again, spread on the changes.
///
/// [`AdaptiveIndex::choice`] tells which one is used.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpatialAdaptive<const EVERY: usize = 1024>;

impl<const EVERY: usize> SpatialAcceleration for SpatialAdaptive<EVERY> {
    type Index<P, const N: usize>
        = AdaptiveIndex<P, N, EVERY>
    where
        P: Number;
}

type GridOf<P, const N: usize> = HashGridIndex<P, N, SpatialHashGridPolicyAdaptive>;

/// The acceleration chosen by an [`AdaptiveIndex`], with its index: to debug or draw it.
#[derive(Debug)]
pub enum AdaptiveChoice<'a, P: Number, const N: usize> {
    HashGrid(&'a HashGridIndex<P, N, SpatialHashGridPolicyAdaptive>),
    TreeBi(&'a TreeBiIndex<P, N>),
    TreeR(&'a TreeRIndex<P, N>),
}

impl<P: Number, const N: usize> AdaptiveChoice<'_, P, N> {
    pub fn name(&self) -> &'static str {
        match self {
            Self::HashGrid(_) => "HashGrid",
            Self::TreeBi(_) => "TreeBi",
            Self::TreeR(_) => "TreeR",
        }
    }
}

#[derive(Clone)]
enum Inner<P: Number, const N: usize> {
    HashGrid(GridOf<P, N>),
    TreeBi(TreeBiIndex<P, N>),
    TreeR(TreeRIndex<P, N>),
}

/// Runs `$body` with `$index` bound to the index, whatever its acceleration.
macro_rules! with_inner {
    ($inner:expr, $index:ident => $body:expr) => {
        match $inner {
            Inner::HashGrid($index) => $body,
            Inner::TreeBi($index) => $body,
            Inner::TreeR($index) => $body,
        }
    };
}

impl<P: Number, const N: usize> Inner<P, N> {
    fn query_work(&self, rect: Rectangle<P, N>) -> usize {
        with_inner!(self, index => index.query_work(rect))
    }
    fn same_kind(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// The [`SpatialIndex`] of [`SpatialAdaptive`].
#[derive(Clone)]
pub struct AdaptiveIndex<P: Number, const N: usize, const EVERY: usize> {
    inner: Inner<P, N>,
    /// The rectangle of each slot, to build the other accelerations.
    rects: Vec<Option<Rectangle<P, N>>>,
    len: usize,
    /// Since the accelerations were last compared.
    changes: usize,
    /// The size of the cells of the last hash grid: a hash grid built again starts with it.
    cell_size: SpatialHashGridPolicyAdaptiveOf<P>,
}

impl<P: Number, const N: usize, const EVERY: usize> AdaptiveIndex<P, N, EVERY> {
    /// The queries tried on each acceleration, at most.
    const SAMPLES: usize = 64;

    /// The acceleration used, with its index.
    pub fn choice(&self) -> AdaptiveChoice<'_, P, N> {
        match &self.inner {
            Inner::HashGrid(index) => AdaptiveChoice::HashGrid(index),
            Inner::TreeBi(index) => AdaptiveChoice::TreeBi(index),
            Inner::TreeR(index) => AdaptiveChoice::TreeR(index),
        }
    }

    /// Counts a change: the accelerations are compared after enough of them.
    fn changed(&mut self) {
        self.changes += 1;
        // Half of the entities: while they are inserted, each time their number doubles.
        if self.changes >= Ord::max(Ord::max(EVERY, 1), self.len / 2) {
            self.compare();
        }
    }

    /// An index of the same kind as `like`, with every entity.
    fn build_like(&self, like: &Inner<P, N>) -> Inner<P, N> {
        let mut index = match like {
            Inner::HashGrid(_) => Inner::HashGrid(HashGridIndex::new(self.cell_size)),
            Inner::TreeBi(_) => Inner::TreeBi(Default::default()),
            Inner::TreeR(_) => Inner::TreeR(Default::default()),
        };
        with_inner!(&mut index, index => {
            for (slot, rect) in self.rects.iter().enumerate() {
                if let Some(rect) = rect {
                    index.insert(slot, *rect);
                }
            }
        });
        if let Inner::HashGrid(grid) = &mut index {
            grid.adapt_until_stable(16);
        }
        index
    }

    /// Builds the other accelerations, and keeps the one doing the least work for some queries.
    fn compare(&mut self) {
        self.changes = 0;
        let stride = Ord::max(self.len / Self::SAMPLES, 1);
        let samples: Vec<Rectangle<P, N>> = self.rects.iter().flatten().step_by(stride).take(Self::SAMPLES).copied().collect();
        if samples.is_empty() {
            return;
        }
        let work = |inner: &Inner<P, N>| samples.iter().map(|rect| inner.query_work(*rect) as u128).sum::<u128>();

        let current = work(&self.inner);
        let mut best: Option<(Inner<P, N>, u128)> = None;
        let kinds = [Inner::HashGrid(GridOf::default()), Inner::TreeBi(Default::default()), Inner::TreeR(Default::default())];
        for kind in kinds.iter().filter(|kind| !kind.same_kind(&self.inner)) {
            let candidate = self.build_like(kind);
            let candidate_work = work(&candidate);
            if best.as_ref().is_none_or(|(_, best_work)| candidate_work < *best_work) {
                best = Some((candidate, candidate_work));
            }
        }
        if let Some((candidate, candidate_work)) = best
            // Clearly better: building it again costs.
            && candidate_work * 10 < current * 8
        {
            if let Inner::HashGrid(grid) = &self.inner {
                self.cell_size = SpatialHashGridPolicyAdaptiveOf::new(grid.cell_size());
            }
            self.inner = candidate;
        }
        if let Inner::HashGrid(grid) = &self.inner {
            self.cell_size = SpatialHashGridPolicyAdaptiveOf::new(grid.cell_size());
        }
    }
}

impl<P: Number, const N: usize, const EVERY: usize> Default for AdaptiveIndex<P, N, EVERY> {
    fn default() -> Self {
        Self {
            inner: Inner::TreeR(Default::default()),
            rects: Vec::new(),
            len: 0,
            changes: 0,
            cell_size: Default::default(),
        }
    }
}
impl<P: Number, const N: usize, const EVERY: usize> fmt::Debug for AdaptiveIndex<P, N, EVERY> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdaptiveIndex").field("choice", &self.choice().name()).field("len", &self.len).finish()
    }
}

impl<P: Number, const N: usize, const EVERY: usize> SpatialIndexInsert<usize, P, N> for AdaptiveIndex<P, N, EVERY> {
    fn insert<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if self.rects.len() <= slot {
            self.rects.resize(slot + 1, None);
        }
        self.rects[slot] = Some(rect);
        self.len += 1;
        with_inner!(&mut self.inner, index => index.insert(slot, rect));
        self.changed();
    }
}
impl<P: Number, const N: usize, const EVERY: usize> SpatialIndexRemove<usize, P, N> for AdaptiveIndex<P, N, EVERY> {
    fn remove<H>(&mut self, slot: usize, rect: H)
    where
        H: GetRectangle<P, N>,
    {
        let rect = rect.rect();
        if self.rects.get_mut(slot).and_then(Option::take).is_some() {
            self.len -= 1;
        }
        with_inner!(&mut self.inner, index => index.remove(slot, rect));
        self.changed();
    }
}
impl<P: Number, const N: usize, const EVERY: usize> SpatialIndexMove<usize, P, N> for AdaptiveIndex<P, N, EVERY> {
    fn move_to<H>(&mut self, slot: usize, old: H, new: H)
    where
        H: GetRectangle<P, N>,
    {
        let (old, new) = (old.rect(), new.rect());
        if let Some(rect) = self.rects.get_mut(slot) {
            *rect = Some(new);
        }
        with_inner!(&mut self.inner, index => index.move_to(slot, old, new));
        self.changed();
    }
}
impl<P: Number, const N: usize, const EVERY: usize> Clear for AdaptiveIndex<P, N, EVERY> {
    fn clear(&mut self) {
        // Keeps the acceleration chosen.
        with_inner!(&mut self.inner, index => index.clear());
        self.rects.clear();
        self.len = 0;
        self.changes = 0;
    }
}
impl<P: Number, const N: usize, const EVERY: usize> SpatialIndexQuery<usize, P, N> for AdaptiveIndex<P, N, EVERY> {
    fn query_intersect_rect_non_determinist<'a>(&'a self, rect: Rectangle<P, N>) -> impl Iterator<Item = usize> + 'a {
        let slots: Vec<usize> = with_inner!(&self.inner, index => index.query_intersect_rect_non_determinist(rect).collect());
        slots.into_iter()
    }
}
