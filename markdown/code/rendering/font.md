
Font
- Should support:
    - ttf
    - otf
    - woff2
    - custom user made font stored inside texture... check the player.rs example for ex


Each glyph 

## Draft don't do it

support 
- FontRasterized: rasterized font
- FontSdf: sdf font using fdsm (also fdsm-ttf-parser ?)

one global enum Font for Rasterized and Sdf

trait to share api betwen
api should at least support:

- query a glyph size
- draw a glyph at a given size
- measure glyph/text, 
- get the optional rasterized texture (none if sdf)
- get or generate the rasterized texture for a given size (also apply to sdf)