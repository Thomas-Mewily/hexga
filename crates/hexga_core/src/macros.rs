#[macro_export]
macro_rules! trait_marker {
    (
        $(#[$meta:meta])*
        $vis:vis trait $name:ident $(< $($gen:ident $(: $gen_bound:path)?),* $(,)? >)? : $($bounds:tt)+
    ) => {
        $(#[$meta])*
        $vis trait $name $(< $($gen $(: $gen_bound)?),* >)? : $($bounds)+ {}
        impl<__T $(, $($gen $(: $gen_bound)?),*)?> $name $(< $($gen),* >)? for __T where __T: $($bounds)+ {}
    };
}

/// Wraps a primitive in a newtype, ex: `wrap_id! { pub struct TouchID(u64); }`.
///
/// The wrapper derives `Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash`.
/// Extra attributes (doc comments, a `cfg_attr` for serde...) can be put before the struct.
/// It has `From<primitive>` to create it, and `From<wrapper>` for the primitive, so `.into()` works both ways.
#[macro_export]
macro_rules! wrap_id {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident($prim:ty);
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $name($prim);

        impl From<$prim> for $name {
            fn from(value: $prim) -> Self {
                Self(value)
            }
        }
        impl From<$name> for $prim {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

pub mod prelude {
    pub use crate::trait_marker;
}
