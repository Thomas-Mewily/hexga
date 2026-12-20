make a new mod ui in the engine for immediate ui. Make the base traits and common type if needed inside a new crate hexga_ui) it's for used for immediate rendering.

Make a really dumb for now stuff to show.

Some stuff may have a fixed size (like checkbox) and don't need to occupy the whole space, while other stuff may occupy the whole space (list)




Should be possible to give custom id

# Include: 
- Automatic layout (but user can force a layout, there an option for the next layout)
- Lazy display over iterated (each element got a fixed size)
- Interface for displaying: 
    - text
    - checkbox
    - radios
    - separator
    - list/iterator
    - progress bar (rectangle)
    - button
...

https://m3.material.io/components