use super::*;
use std::collections::{BTreeMap, HashMap, LinkedList, VecDeque};

/// Something that evolves over time: an animation, a physic body, a timer...
///
/// `P` is the time step, usually the [`Duration`] since the last update.
pub trait Update<P = Duration> {
    /// What an update gives back: nothing, the time it didn't use...
    type Output;
    fn update(&mut self, dt: P) -> Self::Output;
}

/// An [`Update`] that returns the part of the time step it didn't use (ex: what goes past the end of an animation).
pub trait UpdateDt<P = Duration>: Update<P, Output = P> {}
impl<T, P> UpdateDt<P> for T where T: Update<P, Output = P> + ?Sized {}

/// Something that can reach an end.
pub trait Finishable {
    fn is_finished(&self) -> bool;
}

/// Updates every value with the same time step.
fn update_every<'a, T, P>(values: impl IntoIterator<Item = &'a mut T>, dt: P)
where
    T: Update<P> + ?Sized + 'a,
    P: Clone,
{
    for value in values {
        value.update(dt.clone());
    }
}

/// Updates every value with the same time step. Also for the std containers that give a mutable access to their values:
/// arrays, [`Vec`], [`VecDeque`], [`LinkedList`], and the values of a [`HashMap`] or of a [`BTreeMap`].
impl<T, P> Update<P> for [T]
where
    T: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self, dt);
    }
}
impl<T, P, const N: usize> Update<P> for [T; N]
where
    T: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self, dt);
    }
}
impl<T, P> Update<P> for Vec<T>
where
    T: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self, dt);
    }
}
impl<T, P> Update<P> for VecDeque<T>
where
    T: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self, dt);
    }
}
impl<T, P> Update<P> for LinkedList<T>
where
    T: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self, dt);
    }
}
impl<K, V, S, P> Update<P> for HashMap<K, V, S>
where
    V: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self.values_mut(), dt);
    }
}
impl<K, V, P> Update<P> for BTreeMap<K, V>
where
    V: Update<P>,
    P: Clone,
{
    type Output = ();
    fn update(&mut self, dt: P) {
        update_every(self.values_mut(), dt);
    }
}

impl<T, P> Update<P> for Option<T>
where
    T: Update<P>,
{
    type Output = Option<T::Output>;
    fn update(&mut self, dt: P) -> Self::Output {
        self.as_mut().map(|value| value.update(dt))
    }
}
impl<T, P> Update<P> for Box<T>
where
    T: Update<P> + ?Sized,
{
    type Output = T::Output;
    fn update(&mut self, dt: P) -> Self::Output {
        (**self).update(dt)
    }
}
impl<T, P> Update<P> for &mut T
where
    T: Update<P> + ?Sized,
{
    type Output = T::Output;
    fn update(&mut self, dt: P) -> Self::Output {
        (**self).update(dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adds the time steps.
    #[derive(Default)]
    struct Elapsed(u32);
    impl Update<u32> for Elapsed {
        type Output = u32;
        fn update(&mut self, dt: u32) -> u32 {
            self.0 += dt;
            self.0
        }
    }
    fn update(value: &mut (impl Update<u32> + ?Sized)) {
        value.update(2);
    }

    #[test]
    fn every_value_of_a_container_is_updated() {
        let new = || [Elapsed(0), Elapsed(1)];
        fn times<'a>(values: impl IntoIterator<Item = &'a Elapsed>) -> Vec<u32> {
            values.into_iter().map(|value| value.0).collect()
        }

        let mut array = new();
        update(&mut array);
        assert_eq!(times(&array), [2, 3]);
        let mut vec = Vec::from(new());
        update(&mut vec);
        assert_eq!(times(&vec), [2, 3]);
        let mut deque = VecDeque::from(new());
        update(&mut deque);
        assert_eq!(times(&deque), [2, 3]);
        let mut list = LinkedList::from(new());
        update(&mut list);
        assert_eq!(times(&list), [2, 3]);
        let mut map: HashMap<usize, Elapsed> = new().into_iter().enumerate().collect();
        update(&mut map);
        assert_eq!((map[&0].0, map[&1].0), (2, 3));
        let mut tree: BTreeMap<usize, Elapsed> = new().into_iter().enumerate().collect();
        update(&mut tree);
        assert_eq!(times(tree.values()), [2, 3]);
    }

    #[test]
    fn a_wrapper_gives_what_its_value_gives() {
        let mut value = Elapsed(1);
        assert_eq!(Some(&mut value).update(2), Some(3));
        assert_eq!(None::<Elapsed>.update(2), None);
        let mut boxed: Box<dyn Update<u32, Output = u32>> = Box::new(value);
        assert_eq!(boxed.update(2), 5);
        let mut values = vec![boxed];
        update(&mut values);
        assert_eq!(values[0].update(0), 7);
    }
}
