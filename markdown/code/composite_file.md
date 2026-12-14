path can point to item inside a file.

ex: texture atlas.

Either the user have

- texture
    - grass.png
    - stone.png

or

- texture.png
- tetxure.ron // atlas info, because texture contains a portion for grass, stone...

In both case

texture/grass.png should be ok to load an *ImagePortion* (not an image, the image the whole thing).

So a path is a way to localize a *resource*, not a file.
File are resource.
A single file can be composed of other named resource.