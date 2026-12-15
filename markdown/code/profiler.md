Profiler:
profile region of code (already impl).
Should also support creating an named separator (and do it in the engine with new frame).
Should be possible to regroup / visdualize stuff by separator name. (make an example)
Ex: update and draw are not necessayr nested


Allocator:
new allocator type for tracking :
- default alloc: AllocDefault
- how many alloc are made and how much bytes are alloc: AllocTrackBytes<A=AllocDefault> (use atomic usize ?)
- debug/log when allocation/dealloc/realloc happen: AllocWrite<F: ???,A=AllocDefault> /* can be logger, println... */ make typedef for logger AllocLog and AllocPrint
- the path where the alloc happen AllocStacktrace<A=AllocDefault>, also store where each alloc is made.

make a typdef for the AllocDebug = typdef to AllocTrackBytes<AllocStacktrace>> I guess.

make an ZST for the memory (alreayd exist, reuse the zst macro for
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Memory;

and extend it
), it should contains api for how many alloc, the sum of how many byte acted (if it set to track alloc), iterate over allocation (layout + stackatrace)...

Edit the website to add an clickable "alloc" at the right of the profiler button.

The exported profiler html view should agreate the data in real time.
It should be possible to see on the same time line (with some check box to hide some stuff) 
- the different profiled measured zone
- the log
- the alloc (if supported)

(Also each measured zone should also capture it's optional stackstrace, or at least the file and line where it was started/ended)

Bascially all of them should use the same struct (SystemTime is the most appropirate I guess ? Idk if it support millisecond).

Make some example, and for the example, when building, override the default allocator using the AllocDebug if needed. 