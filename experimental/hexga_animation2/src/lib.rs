#![doc = include_str!("../README.md")]

#![allow(unused)] // Tmp remove them
#![allow(dead_code)]
use std::{
    collections::BTreeMap,
    fmt::{Debug, Display},
    ops::{Deref, DerefMut},
    rc::Rc,
    sync::Arc,
};

use hexga_asset::prelude::*;
use hexga_calendar::prelude::*;
use hexga_core::{cfg::*, intern::InternedStr, prelude::*};
use hexga_encoding::prelude::*;
//use hexga:::{GenHashMap, GenID};
use hexga_image::prelude::*;
use hexga_io::prelude::*;
use hexga_math::prelude::*;
use hexga_spatial::prelude::*;
use hexga_random::RngDummy64;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/*
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct Animation<M, P> {
    pub model: M,
    pub player: P,
}

pub struct Animations<T, I>
{
    frames: Vec<AnimationFrame<T,I>>,
    ping_bool: bool,
    repeat: u16,
}


pub struct AnimationFrame<T,I> {
    pub value: T,
    pub duration: Duration,
    /// How to interpolate with the next one
    pub interpolation: I,
}
*/

/*
pub type AnimationName = InternedStr;
pub type AnimationModelID<T> = GenID<T>;

pub struct AnimationPack<T>
{
    leaf : Vec<T>,
    animation: GenHashMap<AnimationName, Animation<T>>
}

pub struct AnimationFrame 
{

}
pub struct Animation<T>
{
    kind: AnimationKind<T>, //Vec<AnimationFrame<T>>,
}
pub enum AnimationKind<T>
{
    Leaf(usize),
    Seq(Vec<AnimationModelID<T>>)
}

pub struct AnimationLeaf
{
    leaf: usize,
    duration: Duration,

}

    */
    
/*
pub struct AnimationFrame
{

}
*/

/*
Animation player know which animation they play.
Animation Pack is just a set of animation.
*/