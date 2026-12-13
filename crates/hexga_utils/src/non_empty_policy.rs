//! Where the non empty collections keep the element that is always there: [`Isolate`] or [`Contiguous`].
//!
//! Each collection has its own policy trait, implemented by both:
//! [`NonEmptyStackPolicy`](crate::non_empty_stack::NonEmptyStackPolicy) and
//! [`NonEmptyVecDequePolicy`](crate::non_empty_vec_deque::NonEmptyVecDequePolicy).

/// The default policy: the element that is always there (the top of a stack, the front of a queue) is stored apart,
/// next to the inner collection. It is read without going through the collection, and a single element doesn't allocate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Isolate;

/// Everything is in the inner collection (a `Vec`, a `VecDeque`), which is only wrapped: the elements stay together (a
/// stack is a slice), but it always allocates, even for a single element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Contiguous;
