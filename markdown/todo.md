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