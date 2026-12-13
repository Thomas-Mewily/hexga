use super::*;

/// Moves everything of another value into this one: like [`Extend`], but each implementation chooses what it gives back
/// (ex: the new ids of the values that were moved).
///
/// ```
/// use hexga_core::collections::Merge;
/// use std::collections::HashSet;
///
/// struct Tags(HashSet<&'static str>);
/// impl Merge for Tags {
///     /// How many were new.
///     type Output = usize;
///     fn merge(&mut self, other: Self) -> usize {
///         let before = self.0.len();
///         self.0.extend(other.0);
///         self.0.len() - before
///     }
/// }
///
/// let mut tags = Tags(HashSet::from(["red"]));
/// // "red" is already there: only "blue" is new.
/// assert_eq!(tags.merge(Tags(HashSet::from(["red", "blue"]))), 1);
/// let tags = tags.merged(Tags(HashSet::from(["blue", "green"])));
/// assert_eq!(tags.0, HashSet::from(["red", "blue", "green"]));
/// ```
pub trait Merge<Rhs = Self> {
    /// What a merge gives back: `()` when there is nothing to say.
    type Output;
    /// Moves every value of `other` into `self`.
    fn merge(&mut self, other: Rhs) -> Self::Output;

    /// `self` with every value of `other` moved in, see [`Self::merge`]: what it gives back is dropped.
    fn merged(mut self, other: Rhs) -> Self
    where
        Self: Sized,
    {
        self.merge(other);
        self
    }
}
