use super::*;
use hexga::image::ImageOf;
use hexga::spatial::{GridView, GridViewMut};
use std::cell::{Cell, RefCell};
use std::ops::{Index, IndexMut};


/// Something with a texture on the gpu to read: it is updated first if it needs to be (see [`GpuImage`]).
///
/// To read it with a sampler, see [`Sampled`].
pub trait GetGpuTexture {
    fn gpu_texture(&self) -> GpuTexture;
}
impl GetGpuTexture for GpuTexture {
    fn gpu_texture(&self) -> GpuTexture {
        self.clone_handle()
    }
}
impl<T: GetGpuTexture> GetGpuTexture for Sampled<T> {
    fn gpu_texture(&self) -> GpuTexture {
        self.value.gpu_texture()
    }
}

/// An image shown by a texture: when the image changes, only the part that changed is uploaded to the gpu, before it is
/// used (see [`GetGpuTexture::gpu_texture`]).
///
/// The image is a grid whose [`EditPolicy`] is a [`DirtyRegion`]: every change of a cell goes through the grid
/// ([`IndexMut`], [`GetMut`], a mutable view...), which tells the region. It is a grid itself ([`IGrid`]), so everything a grid
/// can do, it does: [`GetMut::set`], a cropped view to fill a rectangle ([`GridViewMut::fill_uniform`]), [`Crop`]...
///
/// What can't tell where it changes marks everything: [`DerefMut`] (which gives the grid, and can replace it),
/// [`IGrid::values_mut`], and the ones that change the rectangle ([`SetRectangle`], [`Crop`]...). A change of size gives
/// another texture, the next time it is read.
///
/// A position is the one of the image: the pixel `(0, 0)` is its bottom left one. Drawn, it is on its own rectangle
/// (see [`GetRectangle`]): one unit for each pixel. To read it with another sampler than the default one, use
/// [`Sampled<GpuImage>`](Sampled): it dereferences to the image.
///
/// Serialization and saving use the image data; the GPU texture is recreated when the loaded image is first used.
pub struct GpuImage<C = ColorU8> {
    image: ImageOf<C, DirtyRegion>,
    /// The grid was given by a mutable reference ([`DerefMut`]): it can have been replaced, with a policy that knows nothing.
    replaced: Cell<bool>,
    // Created and updated when drawing, so also with a shared reference.
    texture: RefCell<Option<GpuTexture>>,
}

impl<C> GpuImage<C> {
    pub fn new(image: ImageOf<C>) -> Self {
        Self::from_grid(image.with_policy(DirtyRegion::default()))
    }
    fn from_grid(image: ImageOf<C, DirtyRegion>) -> Self {
        Self { image, replaced: Cell::new(false), texture: RefCell::new(None) }
    }

    /// The grid, with the region that changed as its policy.
    pub fn image(&self) -> &ImageOf<C, DirtyRegion> {
        &self.image
    }
    pub fn into_image(self) -> ImageOf<C> {
        self.image.with_policy(())
    }

    /// The part of the image that is not in the texture yet: `None` when the texture is up to date.
    pub fn dirty_region(&self) -> Option<Rect2i> {
        let size = self.image.size();
        if self.replaced.get() { Some(Rect2i::new(Vec2i::ZERO, size)) } else { self.image.policy().region(size) }
    }
}

impl<C> GpuImage<C>
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    u8: CastRangeFrom<C::Component>,
{
    /// Uploads what changed to the texture, so the next draw doesn't have to. The texture is created the first time, and
    /// again if the size of the image changed: the gpu must be initialized.
    pub fn update(&self) {
        let mut texture = self.texture.borrow_mut();
        let size = self.image.size();
        // A texture can't be empty.
        let texture_size = vec2i(Max::max(size.x, 1), Max::max(size.y, 1));
        let change = self.image.policy();
        let replaced = self.replaced.replace(false);

        let up_to_date_size = texture.as_ref().is_some_and(|texture| texture.size() == texture_size);
        if !up_to_date_size {
            let pixels = match size.area_usize() {
                0 => vec![RgbaU8::new(0, 0, 0, 0)],
                _ => self.image.values().iter().map(|pixel| pixel.to_rgba_u8()).collect(),
            };
            let rgba = ImageOf::<RgbaU8>::from_vec(texture_size, pixels).expect("one pixel for each position");
            *texture = Some(GpuTexture::from(&rgba));
            change.take(size);
            return;
        }

        let region = change.take(size);
        let Some(region) = (if replaced { Some(self.rect()) } else { region }) else { return };
        let region = region.intersect_or_empty(self.rect());
        if region.size.x <= 0 || region.size.y <= 0 {
            return;
        }
        // The rows of the region from the top one, the order of the texture.
        let mut pixels = Vec::with_capacity(region.size.area_usize());
        for y in (region.pos.y..region.pos.y + region.size.y).rev() {
            for x in region.pos.x..region.pos.x + region.size.x {
                pixels.push(self.image[vec2i(x, y)].to_rgba_u8());
            }
        }
        let texture = texture.as_ref().expect("the texture exists with the right size");
        let written = texture.write_pixels(region, &pixels);
        debug_assert!(written, "the region is inside the texture");
    }
}

/// The texture of the image, updated if the image changed: the gpu must be initialized.
///
/// The same texture while the image keeps its size: drawing it doesn't create anything.
impl<C> GetGpuTexture for GpuImage<C>
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    u8: CastRangeFrom<C::Component>,
{
    fn gpu_texture(&self) -> GpuTexture {
        self.update();
        self.texture.borrow().clone_handle().expect("update creates the texture")
    }
}

impl<C> Default for GpuImage<C> {
    /// An empty image.
    fn default() -> Self {
        Self::new(ImageOf::<C>::default())
    }
}
/// A copy of the image, with its own texture: the changes of the clone don't show on the original.
impl<C: Clone> Clone for GpuImage<C> {
    fn clone(&self) -> Self {
        Self::from_grid(self.image.clone())
    }
}
impl<C> std::fmt::Debug for GpuImage<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuImage")
            .field("size", &self.image.size())
            .field("change", self.image.policy())
            .field("texture", &self.texture.borrow().is_some())
            .finish()
    }
}

impl<C> From<ImageOf<C>> for GpuImage<C> {
    fn from(image: ImageOf<C>) -> Self {
        Self::new(image)
    }
}
impl<C> From<GpuImage<C>> for ImageOf<C> {
    fn from(image: GpuImage<C>) -> Self {
        image.into_image()
    }
}

#[cfg(feature = "serde")]
impl<C> Serialize for GpuImage<C>
where
    ImageOf<C, DirtyRegion>: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.image.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de, C> Deserialize<'de> for GpuImage<C>
where
    ImageOf<C>: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        ImageOf::<C>::deserialize(deserializer).map(Self::new)
    }
}

impl<C> Load for GpuImage<C>
where
    ImageOf<C>: Load,
{
    fn load_custom_extensions() -> impl Iterator<Item = &'static extension> {
        ImageOf::<C>::load_custom_extensions()
    }

    fn load_from_reader_with_custom_extension<R>(reader: R, extension: Option<&extension>) -> EncodeResult<Self>
    where
        R: std::io::Read,
    {
        ImageOf::<C>::load_from_reader_with_custom_extension(reader, extension).map(Self::new)
    }
}

impl<C> Save for GpuImage<C>
where
    ImageOf<C, DirtyRegion>: Save,
{
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        ImageOf::<C, DirtyRegion>::save_custom_extensions()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<hexga::encoding::DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        self.image.save_to_writer_with_custom_extension(writer, extension)
    }
}

impl<C> Deref for GpuImage<C> {
    type Target = ImageOf<C, DirtyRegion>;
    fn deref(&self) -> &Self::Target {
        &self.image
    }
}
/// The whole image is uploaded again: the grid can be replaced, and its policy can't tell. See [`GpuImage::image`] and the
/// views to upload a part only.
impl<C> DerefMut for GpuImage<C> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        *self.replaced.get_mut() = true;
        &mut self.image
    }
}

impl<C> IsDirty for GpuImage<C> {
    /// Something changed since the texture was updated.
    fn is_dirty(&self) -> bool {
        self.replaced.get() || self.image.policy().is_dirty()
    }
}
/// Dirty is everything, undirty is nothing: the texture is considered up to date.
impl<C> SetDirty for GpuImage<C> {
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        *self.replaced.get_mut() = false;
        self.image.policy_mut().set_dirty(used);
        self
    }
}

impl<C> GetPosition<int, 2> for GpuImage<C> {
    fn pos(&self) -> Vec2i {
        Vec2i::ZERO
    }
}
impl<C> GetSize<int, 2> for GpuImage<C> {
    fn size(&self) -> Vec2i {
        self.image.size()
    }
}
// Like the grid: keeps the cells inside the rectangle, they move so it starts at zero. The grid tells its policy.
impl<C: Clone> SetPosition<int, 2> for GpuImage<C> {
    fn set_pos(&mut self, pos: Vec2i) -> bool {
        self.image.set_pos(pos)
    }
}
impl<C: Clone> SetSize<int, 2> for GpuImage<C> {
    fn set_size(&mut self, size: Vec2i) -> bool {
        self.image.set_size(size)
    }
}
impl<C: Clone> SetRectangle<int, 2> for GpuImage<C> {
    fn set_rect(&mut self, rect: Rect2i) -> bool {
        self.image.set_rect(rect)
    }
    unsafe fn set_rect_unchecked(&mut self, rect: Rect2i) {
        unsafe { self.image.set_rect_unchecked(rect) }
    }
}
impl<C> Length for GpuImage<C> {
    fn len(&self) -> usize {
        self.image.len()
    }
}

/// The image is a grid, with the layout of an image: the grid it holds does everything, and tells its policy.
impl<C> IGrid<C, int, 2> for GpuImage<C> {
    type WithType<U> = GpuImage<U>;
    type Allocator = <ImageOf<C, DirtyRegion> as IGrid<C, int, 2>>::Allocator;
    type Bijection = <ImageOf<C, DirtyRegion> as IGrid<C, int, 2>>::Bijection;

    fn allocator(&self) -> &Self::Allocator {
        self.image.allocator()
    }

    fn values(&self) -> &[C] {
        self.image.values()
    }
    /// The change can be anywhere: everything is uploaded again.
    fn values_mut(&mut self) -> &mut [C] {
        self.image.values_mut()
    }

    fn into_size_and_values(self) -> (Vec2i, Vec<C, Self::Allocator>) {
        self.image.into_size_and_values()
    }
    unsafe fn from_vec_unchecked<P>(size: P, values: Vec<C, Self::Allocator>) -> Self
    where
        P: Into<Vec2i>,
    {
        Self::new(unsafe { ImageOf::<C>::from_vec_unchecked(size, values) })
    }
}

// The cells: the ones of the grid, that tells its policy when a mutable access is given.
impl<C> Collection<C> for GpuImage<C> {
    type Ref<'a>
        = &'a C
    where
        Self: 'a,
        C: 'a;
}
impl<C> CollectionMut<C> for GpuImage<C> {
    type RefMut<'a>
        = &'a mut C
    where
        Self: 'a,
        C: 'a;
}
impl<P, C> CollectionIndex<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    type Output = C;
    type Ref<'a>
        = &'a C
    where
        Self: 'a,
        C: 'a;
}
impl<P, C> CollectionIndexMut<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    type OutputMut = C;
    type RefMut<'a>
        = &'a mut C
    where
        Self: 'a,
        C: 'a;
}
impl<P, C> Get<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    fn get<'a>(&'a self, pos: P) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        Get::get(&self.image, pos.into())
    }
    unsafe fn get_unchecked<'a>(&'a self, pos: P) -> Self::Ref<'a>
    where
        Self::Output: 'a,
    {
        unsafe { Get::get_unchecked(&self.image, pos.into()) }
    }
}
impl<P, C> TryGet<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    type Error = IndexOutOfBounds<Vec2i, Vec2i>;

    fn try_get<'a>(&'a self, pos: P) -> Result<Self::Ref<'a>, Self::Error>
    where
        Self::Output: 'a,
    {
        TryGet::try_get(&self.image, pos.into())
    }
}
impl<P, C> GetMut<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    fn get_mut<'a>(&'a mut self, pos: P) -> Option<Self::RefMut<'a>>
    where
        Self::OutputMut: 'a,
    {
        GetMut::get_mut(&mut self.image, pos.into())
    }
    unsafe fn get_unchecked_mut<'a>(&'a mut self, pos: P) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        unsafe { GetMut::get_unchecked_mut(&mut self.image, pos.into()) }
    }
}
impl<P, C> TryGetMut<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    fn try_get_mut<'a>(&'a mut self, pos: P) -> Result<Self::RefMut<'a>, Self::Error>
    where
        Self::OutputMut: 'a,
    {
        TryGetMut::try_get_mut(&mut self.image, pos.into())
    }
}
impl<P, C> GetManyMut<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    fn try_get_many_mut<'a, const N2: usize>(&'a mut self, positions: [P; N2]) -> Result<[Self::RefMut<'a>; N2], ManyMutError>
    where
        Self::OutputMut: 'a,
    {
        GetManyMut::try_get_many_mut(&mut self.image, positions.map(Into::into))
    }

    fn get_many_mut<'a, const N2: usize>(&'a mut self, positions: [P; N2]) -> Option<[Self::RefMut<'a>; N2]>
    where
        Self::OutputMut: 'a,
    {
        GetManyMut::get_many_mut(&mut self.image, positions.map(Into::into))
    }
}
impl<P, C> Index<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    type Output = C;
    fn index(&self, pos: P) -> &C {
        &self.image[pos.into()]
    }
}
impl<P, C> IndexMut<P> for GpuImage<C>
where
    P: Into<Vec2i>,
{
    fn index_mut(&mut self, pos: P) -> &mut C {
        &mut self.image[pos.into()]
    }
}

// The views of the image, like the ones of a grid.
impl<C> ISpatialGetView<Vec2i, C, Rect2i, int, 2> for GpuImage<C> {
    type View<'a>
        = GridView<'a, Self, C, int, 2>
    where
        Self: 'a,
        C: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        GridView::new(self)
    }
}
impl<C> ISpatialGetViewMut<Vec2i, C, Rect2i, int, 2> for GpuImage<C> {
    type ViewMut<'a>
        = GridViewMut<'a, Self, C, int, 2>
    where
        Self: 'a,
        C: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        GridViewMut::new(self)
    }
}

// Mapping the image: a new image. The grid tells its policy, and the texture is kept by the maps that give an image of the
// same type.
impl<C> Map for GpuImage<C> {
    type Item = C;
    fn map<F>(self, f: F) -> Self
    where
        F: FnMut(C) -> C,
    {
        Self { image: Map::map(self.image, f), replaced: self.replaced, texture: self.texture }
    }
}
impl<C> MapInto for GpuImage<C> {
    type Item = C;
    type WithType<R> = GpuImage<R>;
    fn map_into<F, R>(self, f: F) -> GpuImage<R>
    where
        F: FnMut(C) -> R,
    {
        GpuImage::from_grid(MapInto::map_into(self.image, f))
    }
}
impl<C> MapZip for GpuImage<C> {
    fn map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: FnMut([C; M]) -> C,
    {
        Self::map_zip_into(this, f)
    }
}
impl<C> MapZipInto for GpuImage<C> {
    fn map_zip_into<F, R, const M: usize>(this: [Self; M], f: F) -> GpuImage<R>
    where
        F: FnMut([C; M]) -> R,
    {
        GpuImage::from_grid(MapZipInto::map_zip_into(this.map(|image| image.image), f))
    }
}
impl<C> ParMap for GpuImage<C> {
    fn par_map<F>(self, f: F) -> Self
    where
        F: Fn(C) -> C + Sync,
        C: Send,
    {
        Self { image: ParMap::par_map(self.image, f), replaced: self.replaced, texture: self.texture }
    }
}
impl<C> ParMapInto for GpuImage<C> {
    fn par_map_into<F, R>(self, f: F) -> GpuImage<R>
    where
        F: Fn(C) -> R + Sync,
        R: Send,
        C: Send,
    {
        GpuImage::from_grid(ParMapInto::par_map_into(self.image, f))
    }
}
impl<C> ParMapZip for GpuImage<C> {
    fn par_map_zip<F, const M: usize>(this: [Self; M], f: F) -> Self
    where
        F: Fn([C; M]) -> C + Sync,
        C: Send,
    {
        Self::par_map_zip_into(this, f)
    }
}
impl<C> ParMapZipInto for GpuImage<C> {
    fn par_map_zip_into<F, R, const M: usize>(this: [Self; M], f: F) -> GpuImage<R>
    where
        F: Fn([C; M]) -> R + Sync,
        R: Send,
        C: Send,
    {
        GpuImage::from_grid(ParMapZipInto::par_map_zip_into(this.map(|image| image.image), f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: RgbaU8 = RgbaU8::new(0, 0, 0, 255);
    const RED: RgbaU8 = RgbaU8::new(255, 0, 0, 255);

    fn image(size: Vec2i) -> GpuImage<RgbaU8> {
        GpuImage::new(ImageOf::new_uniform(size, BLACK))
    }
    fn region(pos: Vec2i, size: Vec2i) -> Option<Rect2i> {
        Some(Rect2i::new(pos, size))
    }
    /// A rectangle of the image filled, through a cropped view.
    fn fill(image: &mut GpuImage<RgbaU8>, rect: Rect2i, color: RgbaU8) {
        let mut view = image.view_mut();
        view.crop(rect);
        view.fill_uniform(color);
    }

    #[test]
    fn a_new_image_is_not_marked_and_the_edits_remember_where() {
        let mut image = image(vec2i(8, 8));
        assert_eq!(image.dirty_region(), None);
        assert!(!image.is_dirty());

        fill(&mut image, Rect2i::new(vec2i(6, 6), vec2i(5, 5)), RED);
        // The part outside of the image is not part of the region.
        assert_eq!(image.dirty_region(), region(vec2i(6, 6), vec2i(2, 2)));
        assert_eq!(image[vec2i(7, 7)], RED);
        assert_eq!(image[vec2i(5, 5)], BLACK);

        // The region is the smallest rectangle around every edit.
        assert!(image.set(vec2i(1, 2), RED));
        assert_eq!(image.dirty_region(), region(vec2i(1, 2), vec2i(7, 6)));
        assert!(!image.set(vec2i(8, 0), RED), "outside of the image");
        assert_eq!(image.dirty_region(), region(vec2i(1, 2), vec2i(7, 6)));
    }

    #[test]
    fn only_a_mutable_access_marks_a_cell() {
        let mut image = image(vec2i(4, 4));
        let _ = image[vec2i(1, 1)];
        let _ = image.get(vec2i(2, 2));
        assert_eq!(image.dirty_region(), None);

        image[vec2i(3, 0)] = RED;
        assert_eq!(image.dirty_region(), region(vec2i(3, 0), Vec2i::ONE));
        assert!(image.get_mut(vec2i(4, 4)).is_none());
        assert_eq!(image.dirty_region(), region(vec2i(3, 0), Vec2i::ONE));

        let [a, b] = image.get_many_mut([vec2i(0, 3), vec2i(1, 3)]).unwrap();
        (*a, *b) = (RED, RED);
        assert_eq!(image.dirty_region(), region(vec2i(0, 0), vec2i(4, 4)));
    }

    #[test]
    fn a_view_marks_the_cells_it_changes_not_the_ones_it_reaches() {
        let mut image = image(vec2i(8, 8));
        // Only a view: nothing changed.
        let mut view = image.view_mut();
        assert_eq!(view.size(), vec2i(8, 8));
        // Cropped before the change: the cells outside are not marked.
        view.crop(Rect2i::new(vec2i(2, 3), vec2i(3, 2)));
        view.for_each_cells_mut(|(_, pixel)| *pixel = RED);
        assert_eq!(image.dirty_region(), region(vec2i(2, 3), vec2i(3, 2)));
        assert_eq!(image[vec2i(2, 3)], RED);
        assert_eq!(image[vec2i(4, 4)], RED);
        assert_eq!(image[vec2i(5, 4)], BLACK);

        image.undirty();
        let mut view = image.view_mut();
        view.crop(Rect2i::new(vec2i(1, 1), vec2i(6, 6)));
        // Many cells of the view, at once.
        let [mut a, mut b] = view.get_many_mut([vec2i(1, 1), vec2i(6, 6)]).unwrap();
        (*a, *b) = (RED, RED);
        assert!(view.get_many_mut([vec2i(0, 0), vec2i(1, 1)]).is_none(), "outside of the view");
        assert!(view.get_many_mut([vec2i(1, 1), vec2i(1, 1)]).is_none(), "the same cell twice");
        assert_eq!(image.dirty_region(), region(vec2i(1, 1), vec2i(6, 6)));
    }

    #[test]
    fn what_can_not_tell_where_it_changes_marks_everything() {
        let mut image = image(vec2i(4, 4));
        let whole = region(Vec2i::ZERO, vec2i(4, 4));
        image.values_mut();
        assert_eq!(image.dirty_region(), whole);

        image.set_dirty(false);
        assert!(!image.is_dirty());
        // The grid can be replaced: the texture can't know.
        *image = ImageOf::<RgbaU8>::new_uniform(vec2i(4, 4), RED).with_policy(DirtyRegion::default());
        assert_eq!(image.dirty_region(), whole);
    }

    #[test]
    fn cropping_and_resizing_mark_everything() {
        let mut image = image(vec2i(6, 4));
        image.set(vec2i(3, 2), RED);
        image.undirty();

        // The cells move: the one at (3, 2) is now at (2, 1).
        assert!(image.set_pos(vec2i(1, 1)));
        assert_eq!(image.size(), vec2i(5, 3));
        assert_eq!(image[vec2i(2, 1)], RED);
        assert_eq!(image.dirty_region(), region(Vec2i::ZERO, vec2i(5, 3)));

        image.undirty();
        assert!(!image.set_size(vec2i(9, 9)), "an image can only shrink");
        assert_eq!(image.dirty_region(), None, "nothing changed");
        assert!(image.resize(vec2i(2, 2)));
        assert_eq!(image.dirty_region(), region(Vec2i::ZERO, vec2i(2, 2)));

        image.undirty();
        image.crop(Rect2i::new(vec2i(1, 1), vec2i(5, 5)));
        assert_eq!(image.size(), vec2i(1, 1));
        assert_eq!(image.dirty_region(), region(Vec2i::ZERO, vec2i(1, 1)));
    }

    #[test]
    fn a_clone_has_its_own_texture() {
        let mut original = image(vec2i(3, 3));
        original.set(vec2i(0, 0), RED);
        let clone = original.clone();
        assert_eq!(clone[vec2i(0, 0)], RED);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn saving_and_loading_keep_pixels_without_gpu_state() {
        let mut original = image(vec2i(2, 2));
        original.set(vec2i(1, 0), RED);
        assert!(original.is_dirty());

        for extension in ["png", "json"] {
            let (bytes, _) = original.save_to_bytes_with_extension(Some(extension)).unwrap();
            let loaded = GpuImage::<RgbaU8>::load_from_bytes_with_extension(&bytes, Some(extension)).unwrap();
            assert_eq!(loaded.size(), original.size());
            assert_eq!(loaded.image().values(), original.image().values());
            assert_eq!(loaded.dirty_region(), None);
            assert!(loaded.texture.borrow().is_none());
        }
    }

    #[test]
    fn it_is_a_grid() {
        let image = image(vec2i(5, 3));
        assert_eq!(image.size(), vec2i(5, 3));
        assert_eq!(image.pos(), Vec2i::ZERO);
        assert_eq!(image.len(), 15);
        assert_eq!(image.view().size(), vec2i(5, 3));
        assert_eq!(image.rect().size, vec2i(5, 3));

        // Everything a grid can be built from.
        let built = GpuImage::<int>::from_fn(vec2i(3, 2), |p| p.x + 10 * p.y);
        assert_eq!(built[vec2i(2, 1)], 12);
        assert_eq!(built.dirty_region(), None);
        assert_eq!(built.view().subgrid(Rect2i::new(vec2i(1, 0), vec2i(2, 2))).size(), vec2i(2, 2));
    }

    #[test]
    fn mapping_gives_a_new_image() {
        let mut image = image(vec2i(2, 2));
        image.set(vec2i(1, 1), RED);
        let mapped = image.clone().map_into(|c| c.r);
        assert_eq!(mapped[vec2i(1, 1)], 255);
        // A new image, everything changed in it.
        assert_eq!(mapped.dirty_region(), region(Vec2i::ZERO, vec2i(2, 2)));
        let same = Map::map(image, |c| RgbaU8::new(c.g, c.g, c.g, 255));
        assert_eq!(same[vec2i(1, 1)], BLACK);
        assert_eq!(same.dirty_region(), region(Vec2i::ZERO, vec2i(2, 2)));
    }

    #[test]
    fn a_sampled_image_dereferences_to_the_image() {
        let mut sampled = Sampled::new(image(vec2i(3, 3)), Sampler::NEAREST);
        sampled.set(vec2i(1, 1), RED);
        assert_eq!(sampled.dirty_region(), region(vec2i(1, 1), Vec2i::ONE));
        assert_eq!(sampled.size(), vec2i(3, 3));
        assert_eq!(sampled.rect().size, vec2i(3, 3));
        assert_eq!(sampled.sampler, Sampler::NEAREST);
    }

    #[test]
    fn a_plain_image_with_the_policy_tracks_the_same_way() {
        let mut image = ImageOf::<RgbaU8>::new_uniform(vec2i(8, 8), BLACK).with_policy(DirtyRegion::default());
        assert_eq!(image.policy().region(image.size()), None);
        image[vec2i(1, 2)] = RED;
        image[vec2i(4, 3)] = RED;
        assert_eq!(image.policy().region(image.size()), region(vec2i(1, 2), vec2i(4, 2)));
    }

    #[cfg(feature = "gpu_backend_noop")]
    #[test]
    fn the_texture_is_created_once_then_updated() {
        crate::buffer::buffer::tests::init_gpu();
        let mut image = image(vec2i(4, 3));
        let texture = image.gpu_texture();
        assert_eq!(texture.size(), vec2i(4, 3));
        assert_eq!(image.dirty_region(), None);

        fill(&mut image, Rect2i::new(vec2i(1, 1), vec2i(2, 1)), RED);
        assert!(image.is_dirty());
        // Same texture, only updated.
        assert_eq!(image.gpu_texture(), texture);
        assert_eq!(image.dirty_region(), None);

        // Another size: another texture.
        *image = ImageOf::<RgbaU8>::new_uniform(vec2i(2, 2), BLACK).with_policy(DirtyRegion::default());
        let resized = image.gpu_texture();
        assert_eq!(resized.size(), vec2i(2, 2));
        assert_ne!(resized, texture);

        // An empty image still has a texture.
        *image = ImageOf::<RgbaU8>::default().with_policy(DirtyRegion::default());
        assert_eq!(image.gpu_texture().size(), Vec2i::ONE);

        // Read with a sampler.
        let sampled = Sampled::new(self::image(vec2i(2, 2)), Sampler::NEAREST);
        assert_eq!(sampled.gpu_texture().size(), vec2i(2, 2));
    }
}
