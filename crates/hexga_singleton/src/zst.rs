//! [`singleton_zst!`]: the zero sized singletons.

/// Declares zero sized singletons: unit structs used as a value (`Input.is_pressed(...)`),
/// giving access to a state stored somewhere else (a static singleton...).
///
/// Derives the basic traits: `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` and `Debug` (the name).
/// A singleton with its own implementation of one of them (like a `Debug` showing its state) can't use it.
///
/// Adds a `# Singleton` section at the end of the documentation: the singleton acts like a tiny module
/// that anyone can extend, with their own trait implemented for it.
///
/// ```
/// use hexga_singleton::prelude::*;
/// use std::sync::atomic::{AtomicU32, Ordering};
///
/// static SCORE: AtomicU32 = AtomicU32::new(0);
///
/// singleton_zst!(
///     /// The score of the player.
///     pub struct Score;
/// );
///
/// impl Score {
///     pub fn add(self, points: u32) {
///         SCORE.fetch_add(points, Ordering::Relaxed);
///     }
///     pub fn get(self) -> u32 {
///         SCORE.load(Ordering::Relaxed)
///     }
/// }
///
/// // Extended like a module, by anyone (another crate...).
/// pub trait ScoreBonus {
///     fn bonus(self);
/// }
/// impl ScoreBonus for Score {
///     fn bonus(self) {
///         self.add(100);
///     }
/// }
///
/// Score.add(5);
/// Score.bonus();
/// assert_eq!(Score.get(), 105);
/// ```
#[macro_export]
macro_rules! singleton_zst {
    ($($(#[$attr:meta])* $vis:vis struct $name:ident;)+) => {
        $(
            $(#[$attr])*
            #[doc = ""]
            #[doc = "# Singleton"]
            #[doc = ""]
            #[doc = concat!("`", stringify!($name), "` is a zero sized singleton: the type is also its only value, used directly (`", stringify!($name), ".method()`).")]
            #[doc = ""]
            #[doc = concat!("It acts like a tiny module that anyone can extend: make your own trait and implement it for `", stringify!($name), "`, its methods can then be called on `", stringify!($name), "` wherever the trait is imported.")]
            #[doc = ""]
            #[doc = "```ignore"]
            #[doc = concat!("pub trait My", stringify!($name), " {")]
            #[doc = "    fn my_method(self);"]
            #[doc = "}"]
            #[doc = ""]
            #[doc = concat!("impl My", stringify!($name), " for ", stringify!($name), " {")]
            #[doc = "    fn my_method(self) { /* ... */ }"]
            #[doc = "}"]
            #[doc = ""]
            #[doc = concat!(stringify!($name), ".my_method();")]
            #[doc = "```"]
            #[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
            $vis struct $name;
        )+
    };
}

#[cfg(test)]
mod tests {
    singleton_zst!(
        /// Private.
        struct Foo;
        pub(crate) struct Bar;
    );

    #[test]
    fn basic_traits_are_derived() {
        assert_eq!(core::mem::size_of::<Foo>(), 0);
        assert_eq!(Foo, Foo::default());
        assert_eq!(format!("{Foo:?} {Bar:?}"), "Foo Bar");
        assert_eq!(Bar.max(Bar), Bar);
    }
}
