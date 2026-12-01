I spatial can contains as many entity in the same time, so the ISpatial api should reflect that

pub struct SpatialEntry<P,K,V,N>
{
	id: Key,
	bounding_box: Rectangle<P,N>,
	value: V
}

pub type SpatialEntryRef<'a,P,K,V,N> = SpatialEntry<P,K,&'a V,N>;
pub type SpatialEntryMut<'a,P,K,V,N> = SpatialEntry<P,K,&'a mut V,N>;

// Todo: don't use tuple and use custom struct instead like SpatialEntry, i didn't fix all
// Todo split in in ISpatial (read only) + ISpatialMut (imply ISpatial bc read write), or even better: 3 traits:
//ISpatialRef (reference), ISpatialMut : ISpatialRef, ISpatial: ISpatialMut (owned it, can move it's element/impl //IntoIterator<SpatialEntry>)
pub trait ISpatial<P, const N: usize>: Length : 

{
    /// How a value is found: its position in a grid, the id of its entity in a spatial.
    type Key: Copy + PartialEq + Hash; // Todo make an ISpatialKey trait helper
    type Value;

    /// The value of the key. Same as [`Get::get`].
    fn at(&'a self, key: Self::Key) -> impl Iterator<Item=SpatialEntryRef<'a,P,Self::Key,Self::Value,N>>;
	
    /// The value of the key. Same as [`GetMut::get_mut`].
    fn at_mut(&'a self, key: Self::Key) -> impl Iterator<Item=SpatialEntryMut<'a,P,Self::Key,mut Self::Value,N>>;
	
	// Todo: even better: move at and at_mut into Get and GetMut impl, and at and at_mut just redirect it if possible
    
	/// Where the value is: its cell in a grid (sized one), the rectangle of its entity in a spatial.
    fn rect_of(&self, key: Self::Key) -> Option<Rectangle<P, N>>;

// just redirect it to a Iterator. Also support IntoIterator
    /// Every value, with its key.
    fn entries(&self) -> impl Iterator<Item = (Self::Key, &Self::Value)>;
    /// Every value, with its key.
    fn entries_mut(&mut self) -> impl Iterator<Item = (Self::Key, &mut Self::Value)>;


    fn query_rect(&self, rect: Rectangle<P, N>) -> impl Iterator<Item = (Self::Key, &mut Self::Value)>;

    /// The values in the rectangle, with their key:
    ///
    /// - in a grid, the cells inside it (its end excluded, like [`Rectangle::is_inside`]),
    /// - in a spatial, the entities overlapping it (touching it included).
    fn query(&self, rect: Rectangle<P, N>) -> impl Iterator<Item = (Self::Key, &Self::Value)>;
    /// The values in the rectangle, with their key (see [`ISpatial::query`]).
    fn query_rect_mut(&mut self, rect: Rectangle<P, N>) -> impl Iterator<Item = (Self::Key, &mut Self::Value)>;


    /// The smallest rectangle containing every value, `None` when there is none.
    fn bounding_box(&self) -> Option<Rectangle<P, N>>
    where
        P: Number,
    {
        self.entries().filter_map(|(key, _)| self.rect_of(key)).reduce(rect_union)
    }
	
	/// The smallest rectangle containing every value, `None` when there is none.
    fn bounding_box_of(&self, keys: impl Iterator<Item=Self::Key>) -> Option<Rectangle<P, N>>
    where
        P: Number;
}
