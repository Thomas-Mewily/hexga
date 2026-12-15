# Draft :

An hashmap (ex: for translation) is also a 

- french.json // contain {"hello":"bonjour", "goodbye":"salut"}

path like 
french/hello
french/goodbye
HashMapEntry<String>
should work and return a


same for vector 

- values // ['a', 'b', 'c']
values/0 => 'a'. If saved
values/1
values/1



Also, path is way to localize a resource, not a file:

- texture
    - foo.png
    - bar.png

- texture.png
- texture.ron // or maybe a different name idk, like "composite". Contains the rectangle info (name + region) about texture.png


Image still represent a single image, but,
Make a new type alias ImageSheet with a custom serde policy (custom serde should S = SerdeGrid should be stored inside grid) that is always an portion of a existing file).

then make another grid/image type that that know if it's a whole file, or a portion of an existing file : 
- ImageSheet (portion of a file)
- Image

ImageSheet support the same operation as Image, except they can't be resized bigger.


Still support most grid operation (except resizing if it's not the whole file)



introduce a new typedef ImagePortion, that know if its an image or if it belong so some portion on a image (for serde)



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



# Overall:

Edit the

Everythings that loadable / savable (trait Load / Save) should also expose method to get / Load / Save / Query internal stuff from Path.
Composite work by using the Get/GetMut (same index and output type, maybe the guard is different) trait from Self to load a portion.
This mean each portion is *indexed*.
Try to make a single generic struct to represent an Indexed Instance of a Composite file that know where it is inside the Composite type, and is able to Save / Load from it (and only load/save the portion).


The  Indexed Instance file may or not load/keep alive it's parent Composite file (still blurry to me). (bool when loading ?) (like for asset, it make sens to keep the parent alive by default because asset are factorized, for for File idk because that a lot of duplicate).


This can impact stuff like Image resizing (only work/available if there space remaning on the texture atlas / packer, may fail).