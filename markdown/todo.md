`#stabilized` in the code = need to refactor later when some feature will be stabilized
`#proper_error` in the code = need to define a proper error type for the result instead of ()

## To-do


## Game Loop

message/update/draw return an Result<> ? (ex: failed to load asset ?)

## Io

FsAsync ?


## Math

Bijection 1D <=> ND, Grid, Triangle, spatial (infinite) + View type
Image

quaternion, rotor, transform

## Doc

use 
#![doc = include_str!("../README.md")]
in more place


## Draft

tweening/easing fn
animation <T: Displayable>, gif...
Idem que grille, custom generic type pour Fmt et Serde/Load/Save




spacial<float,2>
quadtree



static ACTIVE: OnceLock<Mutex<Active>> = OnceLock::new();
static FALLBACK: OnceLock<Config> = OnceLock::new();

use Hexga singleton.

Move hexga singleton into a standalone crate, move the shared trait into hexga_core_utils if needed.

AllocTrack<A: Allocator=???> -> track how many alloc active and how many bytes
AllocLog<A>  => log it / print it


Async FileSystem.

FsAsync
AssetAsync

Grid and Image = same type with one more generic parameter /trait (that delegate the serde impl)
Grid : make the API for bijection


hot reload code (debug /cgf flag?) for fn update/draw for game (not need to reload the game)


Encoding policty pour les vecteur/grid ?
"Palette"/ indexer indirectement les valeurs d'une collection pour mieux les factoriser (en utiliser Ord ? PartialOrd + BinarySearch ? Hash + HashMap<T, usize>)

utile pour les grilles vecteurs et tableau.


## hexga compression

allow to compress type with a policy with serde/serialize/deserialize (ex: no compression/linear, indexed/fatcorised (and how it's factorized: HashMap<T,Idx> ? Using Ord (or a wrapping that impl Ord for PartialOrd that way float are usable)) + binary_search ?)

struct CompressedT<S,T,C> where S: Deref<[T]>, C: CompressPolicy
{
    #[deref], #[deref_mut]
    value: T,
    compression: C // + for serde, if compression is a ZST, don't factorize the field/skip it to avoid having an entry: "compression: ()" in ron/jsn whatever. Even better, in that case, just serde the value directly like if it was serde transparent
}


Every stuff that store a Vec (ex: grid/image) need to expose the compression during serde policy ?

Math have a WithDefault trait/type. Same stuff WithCompression ?




rename hexga io to hexga file system




can you make a new data structure VecCompressed<T,C,A> inside a vec_compressed.rs, impl all the basic std trait, and the hexga traits

todo make CompressIndexedPartialOrd the default





    /// The value at `pos`, stored with `f` first when the position is empty.
    #[track_caller]
    pub fn get_or_insert_with<P, F>(&mut self, pos: P, f: F) -> &mut T
    where
        P: Into<Vector<Idx, N>>,
        F: FnOnce() -> T,
    {
        let pos = pos.into();
        if self.cell(pos).is_none() {
            self.insert(pos, f());
        }
        self.cell_mut(pos).expect("the value was just stored")
    }
	
	this fn is nice, move it to a trait in core.
	
	
	
	
	

pub trait Insert<K, V = ()> {
    /// Insert the (key, value), and return the old value
    fn insert(&mut self, key: K, value: V) -> Option<V>;
    // -> Option<V> + Self::Extra; // ex; passing an GenID ??
}

/// An insertion that can fail, for a collection that can't hold every key.
pub trait TryInsert<K, V = ()>: Insert<K, V> {
    type Error;
    /// Insert the (key, value), and return the old value, or an error when the collection can't hold the key.
    fn try_insert(&mut self, key: K, value: V) -> Result<Option<V>, Self::Error>;
}
Insert could return somethings like an ID ? (ex for inserting inside a Spatial>
	
	
	
Hexga bit set support C: impl Deref<???>
Support Vector and Slice
Use it inside the with_bijection fn that also swap the element order 


Hexga action/undo redo


Readme hexga engine

How it compare to macroquad (similar api, more advance a bit, more dependency mostly for rendering, and the engine is à "coquille vide" Empty shell that ré export other hexga crate. It's "easy' to make a different engine without singleton for ex)



Impl zero for Vec 


Easing enum:
Cos/Sin
Sin(Offset,répétition,amplification)

Sin same pos to save pos for animation ?


Hot reload fn

Trait EventHandler 
Trait AppEventHandler ?


SpacialUnion<C>(pub C) where C Iterator<Item=ISpatial>

Union of ISpatial stuff.


Struct SpatialeIntAndFloat:
s: IPsatial<int>
f:Ispatial<float,...>

enum SpacialIdk<Int,Float>
{
    Int(Psatial<int<)
    Float(spatiale<float>)
}


Lerp: 
Another version
lerp: check if t == 0 return a if t ==1 return b
fast_lerp (no check)



Hexga engine
Native open file/folder popup
Native save as







    /// The values of the key, with where they are.
    ///
    /// At most one for the data structures of this crate: their keys are unique.
    fn at<'a>(&'a self, key: Self::Key) -> impl Iterator<Item = SpatialEntryRef<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;
		
	seem a lot like the Get trait.
	
	
	same with
	pub trait ISpatialMut<P, const N: usize>: ISpatialRef<P, N> {
    /// The values of the key, with where they are (see [`ISpatialRef::at`]).
    fn at_mut<'a>(&'a mut self, key: Self::Key) -> impl Iterator<Item = SpatialEntryMut<'a, P, Self::Key, Self::Value, N>>
    where
        Self::Value: 'a;
	with the GetMut trait
	
	
	
should fn get return iterator ?

trait Get
fn get<'a>(&'a self, index: Idx) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a;

=> 

trait Get
type IterGet<'a> : IntoIter<Item=Self::Ref<'a>>;
fn get<'a>(&'a self, index: Idx) -> IterGet<'a>
    where
        Self::Output: 'a;
		
???



    fn iter(&self) -> GridViewIter<'_, G, T, Idx, N> {
        unsafe { GridViewIter::from_rect_unchecked(self.grid_unchecked(), self.rect()) }
    }



rename SpatialRect X ?
change grid impl to serde compact/indexed by default (need partialOrd)


world data structure: can contains multiple SpatialRectX of different kind (like float<F>, integer<I>...)


iterating on a tree is non determinist right now


view().iter_determinist_in(&mut MyVec);
for v in MyVec
{
    // ...
}






pub struct Keybinding<C, A> {
    pub trigger: C,   // assigned condition (the thing that arms it)
    pub action:  A,   // action to trigger
}