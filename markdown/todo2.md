add text support rendering using

ab_glyph	or fontdue


ad 2D curve support ?


iterator ? 

support line, ray, segment, arc, idx
iterate over surface, tangeant

iterator over surface usign IterStep.

bezier cursve

Make an example with visual shape with stuff that iterate/move over their surface



impl Default for Font and provide a default ttf font.
ImmediateRendering : allow changing font.

should immediate rendering support font stack ? or just set font ?



Make a simple font api:

should support:


A Font is either
    - ttf and otf font, 
    - and image/Bitmap Font Sprite Sheet font page. Each texture contains a X * Y char grid(generally 16 by 16), and every page is numeroted (so page 0 with a 16 x 16 size is ascii char, from 0-255)

+ a private cache for the given size the glyph

is should be possible to measure a text using a Font (make some trait for it), return a custom struct with the measurement( use hexga_math stuff like Vector, Rectangle if needed.)
Try to keep the code generic over the float precision using the Float trait.
