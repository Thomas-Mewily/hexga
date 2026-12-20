#![doc = include_str!("../README.md")]
#![allow(unused_imports)]

use hexga_map_on as map_on;
use std::{
    cmp::Ordering,
    fmt::{self, Debug, Display, Formatter},
    hash::{Hash, Hasher},
    iter::{FusedIterator, Product, Sum},
    marker::PhantomData,
    num::{Saturating, Wrapping},
    ops::*,
};

//use hexga_typedef::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor, ser::SerializeStruct};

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

// pub use hexga_typedef as typedef;

pub use map_on::*;

mod reflection;
pub use reflection::*;

mod arithmetic;
pub use arithmetic::*;

mod map;
pub use map::*;

mod constant;
pub use constant::*;

mod range;
pub use range::*;

mod convert;
pub use convert::*;

mod utils;
pub use utils::*;

pub mod prelude {
    pub use super::traits::*;
    pub use super::{
        abs,

        clamp, // abs
        half,
        //mix,
        lerp,
        max,
        min,
        minus_one,
        one,
        remap,
        zero,
        RoundingMode,
    };
}

pub mod traits {
    pub use crate::{
        Abs,
        CastFrom,
        CastInto,

        CastRangeFrom,
        CastRangeInto,
        Clamp,
        ComponentLength,
        ConstantPolicy,
        Decay,

        Decrement,
        Float,
        Floor,
        Ceil,
        Round,
        RoundTowardZero,
        Rounding,
        Trunc,
        Half,
        HalfOrOne,
        IdentityValue,
        Increment,
        Infinity,
        IsFinite,
        IterSample,
        IterSampleDefault,
        IterSampleDefaultInclusive,
        IntoIteratorStep,
        IteratorStep,
        IterStepExt,
        IterStepMutExt,
        //IterStepDefault,
        //IterStepDefaultInclusive,
        //IterStepMax,
        EvalWithCoef,
        Lerp,
        Map,
        MapInto,
        MapZip,
        MapZipInto,
        ParMap,
        ParMapInto,
        ParMapZip,
        ParMapZipInto,
        Max,
        MaxValue,
        Min,
        MinValue,
        MinusInfinity,
        MinusOne,
        MinusHalf,
        MinusOneIter,
        NaNValue,
        OddOrEven,
        One,
        OneIter,
        OverflowBehavior,
        PartialOrdExt,
        PositiveOrNegative,
        Pow,
        PrimitiveType,
        RangeDefault,
        RemEuclid,
        Remap,
        TakeHalf,
        Three,
        Trigo,
        Two,
        Unit,
        UnwrapZero,
        Zero,
        ZeroIter,
        arithmetic::traits::*,
        //RefMutMap
        convert::cast_primitive::*,
    };
}
