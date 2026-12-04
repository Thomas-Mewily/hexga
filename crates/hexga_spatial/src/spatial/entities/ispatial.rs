//! The spatial interface ([`ispatial`]) of the spatials: a view, a mutable view, and a moving view.
use super::*;
use crate::ispatial::{
    query_rect, whole_space, ISpatialGetView, ISpatialGetViewMove, ISpatialGetViewMut, ISpatialMoveHook, ISpatialViewMove, SpatialEntryMove, SpatialEntryMut,
    SpatialEntryRef,
};
use std::iter::Peekable;

/// The hitbox of an entity: its rectangle.
type Hitbox<P, const N: usize> = Rectangle<P, N>;

/// A read only view of the entities overlapping a rectangle (touching it included).
///
/// Every entity before a crop: its rectangle is then the whole space.
pub struct SpatialEntitiesView<'a, E, P, const N: usize, A = SpatialAccelerationDefault>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    spatial: &'a SpatialEntitiesOf<E, P, N, A>,
    /// `None` for every entity.
    rect: Option<Rectangle<P, N>>,
}
/// A mutable view of the entities overlapping a rectangle (touching it included): their value can change.
///
/// Every entity before a crop: its rectangle is then the whole space.
pub struct SpatialEntitiesViewMut<'a, E, P, const N: usize, A = SpatialAccelerationDefault>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A>,
    /// `None` for every entity.
    rect: Option<Rectangle<P, N>>,
}
/// A moving view of the entities overlapping a rectangle (touching it included): their value and their rectangle can change.
///
/// Every entity before a crop: its rectangle is then the whole space.
pub struct SpatialEntitiesViewMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    spatial: &'a mut SpatialEntitiesOf<E, P, N, A>,
    /// `None` for every entity.
    rect: Option<Rectangle<P, N>>,
}

/// The rectangle of a view: the whole space for every entity.
fn view_rect<P, const N: usize>(rect: Option<Rectangle<P, N>>) -> Rectangle<P, N>
where
    P: SpatialScalar,
{
    rect.unwrap_or_else(whole_space)
}

impl<'a, E, P, const N: usize, A> Clone for SpatialEntitiesView<'a, E, P, N, A>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, E, P, const N: usize, A> Copy for SpatialEntitiesView<'a, E, P, N, A>
where
    P: SpatialScalar,
    A: SpatialAcceleration,
{
}

macro_rules! impl_view {
    ($view:ident) => {
        impl<'a, E, P, const N: usize, A> GetPosition<P, N> for $view<'a, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            fn pos(&self) -> Vector<P, N> {
                view_rect(self.rect).pos
            }
        }
        impl<'a, E, P, const N: usize, A> GetSize<P, N> for $view<'a, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            fn size(&self) -> Vector<P, N> {
                view_rect(self.rect).size
            }
        }
        /// Moves the view: never refused.
        impl<'a, E, P, const N: usize, A> SetPosition<P, N> for $view<'a, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            fn set_pos(&mut self, pos: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(pos, self.size()))
            }
        }
        /// Resizes the view from its start: never refused.
        impl<'a, E, P, const N: usize, A> SetSize<P, N> for $view<'a, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            fn set_size(&mut self, size: Vector<P, N>) -> bool {
                self.set_rect(Rectangle::new(self.pos(), size))
            }
        }
        /// Never refused: the space has no bounds.
        impl<'a, E, P, const N: usize, A> SetRectangle<P, N> for $view<'a, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            fn set_rect(&mut self, rect: Rectangle<P, N>) -> bool {
                self.rect = Some(rect);
                true
            }
            unsafe fn set_rect_unchecked(&mut self, rect: Rectangle<P, N>) {
                self.rect = Some(rect);
            }
        }
    };
}
impl_view!(SpatialEntitiesView);
impl_view!(SpatialEntitiesViewMut);
impl_view!(SpatialEntitiesViewMove);

/// The entities of a [`SpatialEntitiesView`], by slot.
pub struct SpatialEntitiesIter<'a, E, P, const N: usize>
where
    E: 'a,
{
    entities: &'a GenVec<E>,
    slots: Slots<'a, E, P, N>,
}
enum Slots<'a, E, P, const N: usize>
where
    E: 'a,
{
    All(<&'a GenVec<E> as IntoIterator>::IntoIter),
    /// The candidates of the index, to check against the rectangle.
    Rect(std::vec::IntoIter<usize>, Rectangle<P, N>),
}

impl<'a, E, P, const N: usize> Iterator for SpatialEntitiesIter<'a, E, P, N>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
{
    type Item = SpatialEntryRef<'a, GenID<E>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = match &mut self.slots {
            Slots::All(entities) => entities.next()?,
            Slots::Rect(candidates, rect) => loop {
                let slot = candidates.next()?;
                let Some(entity) = self.entities.get_from_index(slot) else {
                    continue;
                };
                if overlaps(&entity.rect(), rect) {
                    break (self.entities.index_to_id(slot), entity);
                }
            },
        };
        Some(SpatialEntryRef::new(id, entity.value(), entity.rect()))
    }
}

/// Walks the entities by slot, keeping the candidates of the index overlapping the rectangle.
///
/// The [`GenVec`] has no mutable access to several values by slot: the entities are walked up to the last candidate.
struct Walk<'a, E, P, const N: usize>
where
    E: 'a,
{
    entities: <&'a mut GenVec<E> as IntoIterator>::IntoIter,
    /// `None` for every entity.
    filter: Option<(Peekable<std::vec::IntoIter<usize>>, Rectangle<P, N>)>,
}

impl<'a, E, P, const N: usize> Walk<'a, E, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
{
    /// `filter`: the candidates of the index (sorted, without duplicate) and the rectangle, `None` for every entity.
    fn new(entities: &'a mut GenVec<E>, filter: Option<(Vec<usize>, Rectangle<P, N>)>) -> Self {
        Self {
            entities: entities.into_iter(),
            filter: filter.map(|(candidates, rect)| (candidates.into_iter().peekable(), rect)),
        }
    }
}

impl<'a, E, P, const N: usize> Iterator for Walk<'a, E, P, N>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
{
    type Item = (GenID<E>, &'a mut E);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some((candidates, _)) = &mut self.filter {
                // Past the last candidate.
                candidates.peek()?;
            }
            let (id, entity) = self.entities.next()?;
            let Some((candidates, rect)) = &mut self.filter else {
                return Some((id, entity));
            };
            while candidates.next_if(|slot| *slot < id.index()).is_some() {}
            if candidates.next_if_eq(&id.index()).is_some() && overlaps(&entity.rect(), rect) {
                return Some((id, entity));
            }
        }
    }
}

/// The entities of a [`SpatialEntitiesViewMut`], by slot.
pub struct SpatialEntitiesIterMut<'a, E, P, const N: usize>
where
    E: 'a,
{
    walk: Walk<'a, E, P, N>,
}

impl<'a, E, P, const N: usize> Iterator for SpatialEntitiesIterMut<'a, E, P, N>
where
    E: ISpatialEntity<P, N>,
    E::Value: 'a,
    P: SpatialScalar,
{
    type Item = SpatialEntryMut<'a, GenID<E>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.walk.next()?;
        let rect = entity.rect();
        Some(SpatialEntryMut::new(id, entity.value_mut(), rect))
    }
}

/// The entities of a [`SpatialEntitiesViewMove`], by slot.
///
/// An entry whose rectangle changed is moved in the index when dropped.
pub struct SpatialEntitiesIterMove<'a, E, P, const N: usize, A = SpatialAccelerationDefault>
where
    E: 'a,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    walk: Walk<'a, E, P, N>,
    /// Only the index (and `indexed`) is accessed through it: the entities are borrowed by `walk`.
    spatial: *mut SpatialEntitiesOf<E, P, N, A>,
    phantom: PhantomData<&'a mut SpatialEntitiesOf<E, P, N, A>>,
}

impl<'a, E, P, const N: usize, A> Iterator for SpatialEntitiesIterMove<'a, E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A>, GenID<E>, E::Value, Hitbox<P, N>, P, N>;

    fn next(&mut self) -> Option<Self::Item> {
        let (id, entity) = self.walk.next()?;
        let old = if E::HAS_MARGIN {
            // Safety: only `indexed` is read, no entry borrows it.
            unsafe { (&*(&raw const (*self.spatial).indexed))[id.index()] }
        } else {
            entity.rect()
        };
        let margin = entity.margin();
        let (rect, value) = entity.rect_and_value_mut();
        // Safety: `spatial` is valid for `'a` (borrowed by the view), and the hook only accesses `indexed` and `index`.
        Some(unsafe { SpatialEntryMove::new(id, value, rect, (old, margin), self.spatial) })
    }
}

/// Moves the entity in the index, like [`SpatialEntitiesOf::set_rect`].
unsafe impl<E, P, const N: usize, A> ISpatialMoveHook<GenID<E>, Hitbox<P, N>> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    /// The rectangle of the entity in the index, and its margin.
    type Extra = (Rectangle<P, N>, P);

    unsafe fn hitbox_moved(this: *mut Self, id: &GenID<E>, rect: &Rectangle<P, N>, (old, margin): &Self::Extra) {
        let slot = id.index();
        // Safety: the entries only borrow the entities, never the index.
        let index = unsafe { &mut *(&raw mut (*this).index) };
        if E::HAS_MARGIN {
            // Still inside its margin: nothing to move in the index.
            if contains(old, rect) {
                return;
            }
            let new = grown(*rect, *margin);
            unsafe { (&mut *(&raw mut (*this).indexed))[slot] = new };
            index.moved(slot, *old, new);
        } else if old != rect {
            index.moved(slot, *old, *rect);
        }
    }
}

/// The entities overlapping the view (touching it included), by slot.
impl<'a, E, P, const N: usize, A> IntoIterator for SpatialEntitiesView<'a, E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryRef<'a, GenID<E>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIter<'a, E, P, N>;

    fn into_iter(self) -> Self::IntoIter {
        let entities = &self.spatial.entities;
        let slots = match query_rect(self.rect) {
            None => Slots::All(entities.into_iter()),
            Some(rect) => Slots::Rect(self.spatial.candidates(rect).into_iter(), rect),
        };
        SpatialEntitiesIter { entities, slots }
    }
}
/// The entities overlapping the view (touching it included), by slot.
impl<'a, E, P, const N: usize, A> IntoIterator for SpatialEntitiesViewMut<'a, E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryMut<'a, GenID<E>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMut<'a, E, P, N>;

    fn into_iter(self) -> Self::IntoIter {
        let SpatialEntitiesOf { entities, indexed: _, index } = self.spatial;
        let filter = query_rect(self.rect).map(|rect| {
            let mut slots = Vec::new();
            index.query(rect, &mut |slot| slots.push(slot));
            slots.sort_unstable();
            slots.dedup();
            (slots, rect)
        });
        SpatialEntitiesIterMut {
            walk: Walk::new(entities, filter),
        }
    }
}
/// The entities overlapping the view (touching it included), by slot.
/// An entry whose rectangle changed is moved in the index when dropped.
impl<'a, E, P, const N: usize, A> IntoIterator for SpatialEntitiesViewMove<'a, E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type Item = SpatialEntryMove<'a, SpatialEntitiesOf<E, P, N, A>, GenID<E>, E::Value, Hitbox<P, N>, P, N>;
    type IntoIter = SpatialEntitiesIterMove<'a, E, P, N, A>;

    fn into_iter(self) -> Self::IntoIter {
        let filter = query_rect(self.rect).map(|rect| (self.spatial.candidates(rect), rect));
        let spatial: *mut SpatialEntitiesOf<E, P, N, A> = self.spatial;
        // Safety: everything goes through `spatial` from now on: the entities for the walk, the index for the entries.
        // The walk only borrows the entities field, the entries only access the `indexed` and `index` fields.
        let walk = Walk::new(unsafe { &mut *(&raw mut (*spatial).entities) }, filter);
        SpatialEntitiesIterMove {
            walk,
            spatial,
            phantom: PhantomData,
        }
    }
}

impl<'a, E, P, const N: usize, A> ISpatialViewMove<'a, SpatialEntitiesOf<E, P, N, A>, GenID<E>, E::Value, Hitbox<P, N>, P, N>
    for SpatialEntitiesViewMove<'a, E, P, N, A>
where
    E: ISpatialEntity<P, N> + 'a,
    P: SpatialScalar,
    A: SpatialAcceleration + 'a,
{
    fn hitbox_map<F, R>(&mut self, id: GenID<E>, f: F) -> Option<R>
    where
        F: FnOnce(&mut Rectangle<P, N>) -> R,
    {
        let mut result = None;
        self.spatial.update(id, |entity| result = Some(f(entity.rect_and_value_mut().0)));
        result
    }
}

impl<E, P, const N: usize, A> ISpatialGetView<GenID<E>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        SpatialEntitiesView { spatial: self, rect: None }
    }
}
impl<E, P, const N: usize, A> ISpatialGetViewMut<GenID<E>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type ViewMut<'a>
        = SpatialEntitiesViewMut<'a, E, P, N, A>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        SpatialEntitiesViewMut { spatial: self, rect: None }
    }
}
impl<E, P, const N: usize, A> ISpatialGetViewMove<GenID<E>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesOf<E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type ViewMove<'a>
        = SpatialEntitiesViewMove<'a, E, P, N, A>
    where
        Self: 'a,
        E::Value: 'a;
    fn view_move<'a>(&'a mut self) -> Self::ViewMove<'a> {
        SpatialEntitiesViewMove { spatial: self, rect: None }
    }
}

impl<'s, E, P, const N: usize, A> ISpatialGetView<GenID<E>, E::Value, Hitbox<P, N>, P, N> for SpatialEntitiesView<'s, E, P, N, A>
where
    E: ISpatialEntity<P, N>,
    P: SpatialScalar,
    A: SpatialAcceleration,
{
    type View<'a>
        = SpatialEntitiesView<'a, E, P, N, A>
    where
        Self: 'a,
        E::Value: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        *self
    }
}

macro_rules! impl_get_view_of_mut {
    ($view:ident) => {
        impl<'s, E, P, const N: usize, A> ISpatialGetView<GenID<E>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            type View<'a>
                = SpatialEntitiesView<'a, E, P, N, A>
            where
                Self: 'a,
                E::Value: 'a;
            fn view<'a>(&'a self) -> Self::View<'a> {
                SpatialEntitiesView {
                    spatial: self.spatial,
                    rect: self.rect,
                }
            }
        }
        impl<'s, E, P, const N: usize, A> ISpatialGetViewMut<GenID<E>, E::Value, Hitbox<P, N>, P, N> for $view<'s, E, P, N, A>
        where
            E: ISpatialEntity<P, N>,
            P: SpatialScalar,
            A: SpatialAcceleration,
        {
            type ViewMut<'a>
                = SpatialEntitiesViewMut<'a, E, P, N, A>
            where
                Self: 'a,
                E::Value: 'a;
            fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
                SpatialEntitiesViewMut {
                    spatial: self.spatial,
                    rect: self.rect,
                }
            }
        }
    };
}
impl_get_view_of_mut!(SpatialEntitiesViewMut);
impl_get_view_of_mut!(SpatialEntitiesViewMove);
