
An hashmap (ex: for translation) is also a 

- french.json // contain {"hello":"bonjour", "goodbye":"salut"}

path like 
french/hello
french/goodbye
HashMapEntry<String>
should work and return a



struct IndexedEntry<Idx,C>
    where C: Get<Idx>
{
    index: Idx,
    value: C::Output,
} // + serde impl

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



introduce a new type ImagePortion, that know if its an image or if it belong so some portion on a image (for serde)