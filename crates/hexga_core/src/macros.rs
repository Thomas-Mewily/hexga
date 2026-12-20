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

/// The extension traits of a stack of `$value`, to name its operations: `push_color(color)` instead of `Push::<Color>::push(color)`.
///
/// ```
/// use hexga_core::{prelude::*, stack_extension};
///
/// stack_extension! {
///     /// The stack of names.
///     pub stack(String) {
///         NameStackPush::push_name(name: impl Into<String> => name.into());
///         NameStackDup::dup_name;
///         NameStackPop::pop_name -> String;
///         NameStackScope::{scope_name, scope_name_fn};
///         NameStackExtension;
///     }
/// }
///
/// let mut names = vec![];
/// names.push_name("foo");
/// assert_eq!(names.pop_name().unwrap(), "foo");
/// ```
/// - `Push`: `argument: Type => value` converts the argument to the value of the stack.
/// - `Pop`: `-> Type => function` converts the popped value (optional).
/// - `Scope`: with a guard, and with a function (which can have a second, shorter name: `{scope_name, scope_name_fn, with_name}`). For the types with a [`ScopeWith`](crate::utils::ScopeWith) of the value,
///   so the guard of a singleton doesn't borrow it: `let _red = Draw.scope_color(Color::RED);`.
/// - The last trait is all of them.
///
/// A generic stack: `pub stack<F: Float = float; const N: usize = 4>(Matrix<F, N, N>) { .. }`.
#[macro_export]
macro_rules! stack_extension {
    (
        $(#[$meta:meta])*
        $vis:vis stack $(<$($gen:ident $(: $gen_bound:path)? = $gen_default:ty),+ $(; const $n:ident: usize = $n_default:literal)?>)? ($value:ty) {
            $push:ident::$push_fn:ident($arg:ident: $arg_ty:ty => $arg_value:expr);
            $dup:ident::$dup_fn:ident;
            $pop:ident::$pop_fn:ident -> $pop_ty:ty $(=> $pop_map:expr)?;
            $scope:ident::{$scope_guard:ident, $scope_fn:ident $(, $with_fn:ident)?};
            $extension:ident;
        }
    ) => {
        $vis trait $push $(<$($gen $(: $gen_bound)? = $gen_default),+ $(, const $n: usize = $n_default)?>)?: $crate::collections::Push<$value> {
            /// Pushes the value: it becomes the current one, until it is popped.
            fn $push_fn(&mut self, $arg: $arg_ty) -> Self::Output {
                $crate::collections::Push::<$value>::push(self, $arg_value)
            }
        }
        impl<__T $(, $($gen $(: $gen_bound)?),+ $(, const $n: usize)?)?> $push $(<$($gen),+ $(, $n)?>)? for __T where __T: $crate::collections::Push<$value> {}

        $vis trait $dup $(<$($gen $(: $gen_bound)? = $gen_default),+ $(, const $n: usize = $n_default)?>)?: $crate::collections::Dup<$value> {
            /// Pushes a copy of the current value.
            fn $dup_fn(&mut self) -> bool {
                $crate::collections::Dup::<$value>::dup(self)
            }
        }
        impl<__T $(, $($gen $(: $gen_bound)?),+ $(, const $n: usize)?)?> $dup $(<$($gen),+ $(, $n)?>)? for __T where __T: $crate::collections::Dup<$value> {}

        $vis trait $pop $(<$($gen $(: $gen_bound)? = $gen_default),+ $(, const $n: usize = $n_default)?>)?: $crate::collections::Pop<$value> {
            /// Removes the current value and restores the previous one. Returns the removed one, `None` if nothing is removed.
            fn $pop_fn(&mut self) -> Option<$pop_ty> {
                $crate::collections::Pop::<$value>::pop(self)$(.map($pop_map))?
            }
        }
        impl<__T $(, $($gen $(: $gen_bound)?),+ $(, const $n: usize)?)?> $pop $(<$($gen),+ $(, $n)?>)? for __T where __T: $crate::collections::Pop<$value> {}

        $vis trait $scope $(<$($gen $(: $gen_bound)? = $gen_default),+ $(, const $n: usize = $n_default)?>)?: $crate::utils::ScopeWith<$value> {
            /// Pushes the value, popped when the guard is dropped.
            #[must_use = "the value is popped when the guard is dropped"]
            #[track_caller]
            fn $scope_guard(&mut self, $arg: $arg_ty) -> <Self as $crate::utils::ScopeWith<$value>>::Scope<'_> {
                $crate::utils::ScopeWith::<$value>::scope_with(self, &$arg_value)
            }
            /// Pushes the value during the function, popped after it, even if it panics.
            #[track_caller]
            fn $scope_fn<__R>(&mut self, $arg: $arg_ty, f: impl FnOnce(&mut Self) -> __R) -> __R {
                $crate::utils::ScopeWith::<$value>::scope_fn_with(self, $arg_value, |scope| f(&mut **scope))
            }
            $(
                /// A shorter name for the scope with a function: pushes the value during the function, popped after it, even if it panics.
                #[track_caller]
                fn $with_fn<__R>(&mut self, $arg: $arg_ty, f: impl FnOnce(&mut Self) -> __R) -> __R {
                    $crate::utils::ScopeWith::<$value>::scope_fn_with(self, $arg_value, |scope| f(&mut **scope))
                }
            )?
        }
        impl<__T $(, $($gen $(: $gen_bound)?),+ $(, const $n: usize)?)?> $scope $(<$($gen),+ $(, $n)?>)? for __T where __T: $crate::utils::ScopeWith<$value> {}

        $(#[$meta])*
        $vis trait $extension $(<$($gen $(: $gen_bound)? = $gen_default),+ $(, const $n: usize = $n_default)?>)?: $push $(<$($gen),+ $(, $n)?>)? + $dup $(<$($gen),+ $(, $n)?>)? + $pop $(<$($gen),+ $(, $n)?>)? + $scope $(<$($gen),+ $(, $n)?>)? {}
        impl<__T $(, $($gen $(: $gen_bound)?),+ $(, const $n: usize)?)?> $extension $(<$($gen),+ $(, $n)?>)? for __T where __T: $push $(<$($gen),+ $(, $n)?>)? + $dup $(<$($gen),+ $(, $n)?>)? + $pop $(<$($gen),+ $(, $n)?>)? + $scope $(<$($gen),+ $(, $n)?>)? {}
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
    pub use crate::{stack_extension, trait_marker};
}
