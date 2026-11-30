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