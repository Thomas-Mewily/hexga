use super::*;

/// A bijection between a `Source` and a `Target`, which needs a context `Ctx` (e.g. the size of a grid).
///
/// Implemented by zero-sized marker types: the functions don't take `&self`, only a reference to the context.
///
/// # Safety
///
/// For a given `ctx`, [`BijectionFn::to_target`] and [`BijectionFn::to_source`] must be inverse bijections.
/// Containers rely on it to access their storage without bounds checks.
pub unsafe trait BijectionFn<Ctx: ?Sized> {
    type Source;
    type Target;

    fn to_target(ctx: &Ctx, src: Self::Source) -> Option<Self::Target>;
    fn to_source(ctx: &Ctx, target: Self::Target) -> Option<Self::Source>;

    /// # Safety
    ///
    /// `src` must be valid for `ctx`.
    #[inline(always)]
    #[track_caller]
    unsafe fn to_target_unchecked(ctx: &Ctx, src: Self::Source) -> Self::Target {
        Self::to_target(ctx, src).expect("bijection fail")
    }

    /// # Safety
    ///
    /// `target` must be valid for `ctx`.
    #[inline(always)]
    #[track_caller]
    unsafe fn to_source_unchecked(ctx: &Ctx, target: Self::Target) -> Self::Source {
        Self::to_source(ctx, target).expect("bijection fail")
    }
}

/// The identity bijection: the source is the target.
pub struct BijectionIdentity<T> {
    phantom: PhantomData<T>,
}
impl<T> BijectionIdentity<T> {
    pub const fn new() -> Self {
        Self { phantom: PhantomData }
    }
}

unsafe impl<T, Ctx: ?Sized> BijectionFn<Ctx> for BijectionIdentity<T> {
    type Source = T;
    type Target = T;
    #[inline(always)]
    fn to_target(_: &Ctx, src: Self::Source) -> Option<Self::Target> {
        Some(src)
    }
    #[inline(always)]
    fn to_source(_: &Ctx, target: Self::Target) -> Option<Self::Source> {
        Some(target)
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(_: &Ctx, src: Self::Source) -> Self::Target {
        src
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(_: &Ctx, target: Self::Target) -> Self::Source {
        target
    }
}

/// The inverse bijection of `B`: its source is the target of `B`.
pub struct BijectionInverse<B> {
    phantom: PhantomData<B>,
}
impl<B> BijectionInverse<B> {
    pub const fn new() -> Self {
        Self { phantom: PhantomData }
    }
}

unsafe impl<B, Ctx: ?Sized> BijectionFn<Ctx> for BijectionInverse<B>
where
    B: BijectionFn<Ctx>,
{
    type Source = B::Target;
    type Target = B::Source;
    #[inline(always)]
    fn to_target(ctx: &Ctx, src: Self::Source) -> Option<Self::Target> {
        B::to_source(ctx, src)
    }
    #[inline(always)]
    fn to_source(ctx: &Ctx, target: Self::Target) -> Option<Self::Source> {
        B::to_target(ctx, target)
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(ctx: &Ctx, src: Self::Source) -> Self::Target {
        unsafe { B::to_source_unchecked(ctx, src) }
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(ctx: &Ctx, target: Self::Target) -> Self::Source {
        unsafe { B::to_target_unchecked(ctx, target) }
    }
}

/// The composition of two bijections sharing the same context: `B1` then `B2`.
pub struct BijectionCombine<B1, B2> {
    phantom: PhantomData<(B1, B2)>,
}
impl<B1, B2> BijectionCombine<B1, B2> {
    pub const fn new() -> Self {
        Self { phantom: PhantomData }
    }
}

unsafe impl<B1, B2, Ctx: ?Sized> BijectionFn<Ctx> for BijectionCombine<B1, B2>
where
    B1: BijectionFn<Ctx>,
    B2: BijectionFn<Ctx, Source = B1::Target>,
{
    type Source = B1::Source;
    type Target = B2::Target;
    #[inline(always)]
    fn to_target(ctx: &Ctx, src: Self::Source) -> Option<Self::Target> {
        B2::to_target(ctx, B1::to_target(ctx, src)?)
    }
    #[inline(always)]
    fn to_source(ctx: &Ctx, target: Self::Target) -> Option<Self::Source> {
        B1::to_source(ctx, B2::to_source(ctx, target)?)
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(ctx: &Ctx, src: Self::Source) -> Self::Target {
        unsafe { B2::to_target_unchecked(ctx, B1::to_target_unchecked(ctx, src)) }
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(ctx: &Ctx, target: Self::Target) -> Self::Source {
        unsafe { B1::to_source_unchecked(ctx, B2::to_source_unchecked(ctx, target)) }
    }
}

/// Reverses the indices of a collection: `len - 1 - i`. The context is the collection itself.
pub struct BijectionRev;

unsafe impl<C> BijectionFn<C> for BijectionRev
where
    C: Length + ?Sized,
{
    type Source = usize;
    type Target = usize;
    #[inline(always)]
    fn to_target(ctx: &C, src: usize) -> Option<usize> {
        let len = ctx.len();
        (src < len).then(|| len - 1 - src)
    }
    #[inline(always)]
    fn to_source(ctx: &C, target: usize) -> Option<usize> {
        Self::to_target(ctx, target)
    }
    #[inline(always)]
    unsafe fn to_target_unchecked(ctx: &C, src: usize) -> usize {
        ctx.len() - 1 - src
    }
    #[inline(always)]
    unsafe fn to_source_unchecked(ctx: &C, target: usize) -> usize {
        unsafe { Self::to_target_unchecked(ctx, target) }
    }
}

// Manual impls: the markers must not require anything from their generic parameters.
macro_rules! impl_marker_traits {
    ($name:ident $(< $($generic:ident),* >)?, $debug:literal, $default:expr) => {
        impl$(<$($generic),*>)? Clone for $name$(<$($generic),*>)? {
            fn clone(&self) -> Self { *self }
        }
        impl$(<$($generic),*>)? Copy for $name$(<$($generic),*>)? {}
        impl$(<$($generic),*>)? Default for $name$(<$($generic),*>)? {
            fn default() -> Self { $default }
        }
        impl$(<$($generic),*>)? PartialEq for $name$(<$($generic),*>)? {
            fn eq(&self, _: &Self) -> bool { true }
        }
        impl$(<$($generic),*>)? Eq for $name$(<$($generic),*>)? {}
        impl$(<$($generic),*>)? PartialOrd for $name$(<$($generic),*>)? {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
        }
        impl$(<$($generic),*>)? Ord for $name$(<$($generic),*>)? {
            fn cmp(&self, _: &Self) -> Ordering { Ordering::Equal }
        }
        impl$(<$($generic),*>)? Hash for $name$(<$($generic),*>)? {
            fn hash<H: Hasher>(&self, _: &mut H) {}
        }
        impl$(<$($generic),*>)? fmt::Debug for $name$(<$($generic),*>)? {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str($debug) }
        }
    };
}

impl_marker_traits!(BijectionIdentity<T>, "BijectionIdentity", Self::new());
impl_marker_traits!(BijectionInverse<B>, "BijectionInverse", Self::new());
impl_marker_traits!(BijectionCombine<B1, B2>, "BijectionMap", Self::new());
impl_marker_traits!(BijectionRev, "BijectionRev", Self);
