//! [`singleton_zst!`]: the zero sized singletons.

/// Declares zero sized singletons: unit structs used as a value (`Input.is_pressed(...)`),
/// giving access to a state stored somewhere else (a static singleton...).
///
/// Derives the basic traits: `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`.
/// `Debug` is not derived: implement it yourself, for example to show the state of the singleton.
/// A singleton with its own implementation of one of the derived traits can't use this macro for it.
///
/// Adds a `# Singleton` section at the end of the documentation: the singleton acts like a tiny module
/// that anyone can extend, with their own trait implemented for it.
///
/// ```
/// use hexga_core_utils::singleton_zst;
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
            #[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
            $vis struct $name;
        )+
    };
}

#[cfg(test)]
mod tests {
    // The crate is `no_std`: the tests use `std` for `format!`.
    extern crate std;
    use std::format;

    singleton_zst!(
        /// Private.
        struct Foo;
        pub(crate) struct Bar;
    );

    impl core::fmt::Debug for Foo {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("Foo").finish()
        }
    }

    impl core::fmt::Debug for Bar {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.debug_struct("Bar").finish()
        }
    }

    #[test]
    fn basic_traits_are_derived() {
        assert_eq!(core::mem::size_of::<Foo>(), 0);
        assert_eq!(Foo, Foo::default());
        assert_eq!(format!("{Foo:?} {Bar:?}"), "Foo Bar");
        assert_eq!(Bar.max(Bar), Bar);
    }
}
