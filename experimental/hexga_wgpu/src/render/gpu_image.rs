use super::*;
use hexga::image::ImageOf;
use hexga::spatial::{GridView, GridViewMut};
use std::cell::RefCell;
use std::ops::{Index, IndexMut};

/// A pixel a [`GpuImage`] can show: it is converted to 8 bits rgba to fill its texture.
pub trait GpuPixel {
    fn to_gpu_pixel(&self) -> RgbaU8;
}
impl<C> GpuPixel for C
where
    C: IColor<ToRgba<u8> = RgbaU8>,
    u8: CastRangeFrom<C::Component>,
{
    fn to_gpu_pixel(&self) -> RgbaU8 {
        self.to_rgba_u8()
    }
}

/// What changed in a [`GpuImage`] since its texture was updated for the last time.
///
/// Like a dirty flag, but it remembers where: only this part is uploaded to the gpu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DirtyRegion {
    /// Nothing: the texture is up to date.
    #[default]
    Clean,
    /// The smallest rectangle containing everything that changed.
    Region(Rect2i),
    /// Everything, or something that can't be located.
    All,
}

impl DirtyRegion {
    /// Something changed in `rect`: it is added to the region.
    pub fn mark_rect(&mut self, rect: Rect2i) {
        if rect.size.x <= 0 || rect.size.y <= 0 {
            return;
        }
        *self = match *self {
            Self::Clean => Self::Region(rect),
            Self::Region(old) => {
                let min = old.pos.min(rect.pos);
                let max = (old.pos + old.size).max(rect.pos + rect.size);
                Self::Region(Rect2i::new(min, max - min))
            }
            Self::All => Self::All,
        };
    }

    /// Something changed, anywhere.
    pub fn mark_all(&mut self) {
        *self = Self::All;
    }

    /// The part to upload for an image of this `size`: `None` when clean.
    pub fn region(&self, size: Vec2i) -> Option<Rect2i> {
        match *self {
            Self::Clean => None,
            Self::Region(rect) => Some(rect),
            Self::All => Some(Rect2i::new(Vec2i::ZERO, size)),
        }
    }

    /// The change, and clean again.
    fn take(&mut self) -> Self {
        let change = *self;
        *self = Self::Clean;
        change
    }
}
impl IsDirty for DirtyRegion {
    fn is_dirty(&self) -> bool {
        *self != Self::Clean
    }
}
/// Dirty is everything, undirty is nothing.
impl SetDirty for DirtyRegion {
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        *self = if used { Self::All } else { Self::Clean };
        self
    }
}

/// The region of an image (or any 2d grid) that changed, told by the grid itself: the cells handed out to be changed, and
/// everything when it can't be located (see [`EditPolicy`]).
///
/// ```ignore
/// let mut image = ImageOf::<ColorU8>::new_uniform(vec2i(8, 8), color).with_policy(DirtyRegion::default());
/// image[vec2i(1, 2)] = other;
/// assert_eq!(*image.policy(), DirtyRegion::Region(Rect2i::new(vec2i(1, 2), Vec2i::ONE)));
/// ```
impl EditPolicy<Vec2i, Rect2i> for DirtyRegion {
    fn inserted(&mut self, _: Vec2i, hitbox: &Rect2i) {
        self.mark_rect(*hitbox);
    }
    fn removed(&mut self, _: Vec2i, hitbox: &Rect2i) {
        self.mark_rect(*hitbox);
    }
    fn moved(&mut self, _: Vec2i, from: &Rect2i, to: &Rect2i) {
        self.mark_rect(*from);
        self.mark_rect(*to);
    }
    fn edited(&mut self, _: Vec2i, hitbox: &Rect2i) {
        self.mark_rect(*hitbox);
    }
    fn changed_all(&mut self) {
        self.mark_all();
    }
}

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

/// What lives on the gpu: filled when drawing.
#[derive(Debug, Default)]
struct GpuImageState {
    change: DirtyRegion,
    texture: Option<GpuTexture>,
}

/// An image shown by a texture: when the image changes, only the part that changed is uploaded to the gpu, before it is
/// used (see [`GetGpuTexture::gpu_texture`]).
///
/// It is a grid ([`IGrid`]), so its views ([`ISpatialGetViewMut::view_mut`], [`Crop::crop`] on a view...) are the ones of any
/// grid. Every change of a cell goes through [`IndexMut`] or [`GetMut`]: they remember where, so a view only marks the
/// cells it changes, not all the ones it can reach. [`Self::fill_rect`] marks its rectangle at once.
///
/// What can't tell where it changes marks everything: [`DerefMut`], [`IGrid::values_mut`], and the ones that change the
/// rectangle ([`SetRectangle`], [`Crop`]...). A change of size gives another texture, the next time it is read.
///
/// A position is the one of the image: the pixel `(0, 0)` is its bottom left one. Drawn, it is on its own rectangle
/// (see [`GetRectangle`]): one unit for each pixel. To read it with another sampler than the default one, use
/// [`Sampled<GpuImage>`](Sampled): it dereferences to the image.
///
/// Serialization and saving use the image data; the GPU texture is recreated when the loaded image is first used.
pub struct GpuImage<C = ColorU8> {
    image: ImageOf<C>,
    // Updated when drawing, so also with a shared reference.
    gpu: RefCell<GpuImageState>,
}

impl<C> GpuImage<C> {
    pub fn new(image: ImageOf<C>) -> Self {
        Self {
            image,
            gpu: RefCell::new(GpuImageState::default()),
        }
    }

    pub fn image(&self) -> &ImageOf<C> {
        &self.image
    }
    pub fn into_image(self) -> ImageOf<C> {
        self.image
    }

    /// The part of the image that is not in the texture yet.
    pub fn dirty_region(&self) -> DirtyRegion {
        self.gpu.borrow().change
    }

    /// The change of something in `rect` (the part outside of the image is ignored).
    pub fn mark_rect(&mut self, rect: Rect2i) -> &mut Self {
        let rect = rect.intersect_or_empty(self.rect_i());
        self.gpu.get_mut().change.mark_rect(rect);
        self
    }
    /// The change of something, anywhere.
    pub fn mark_all(&mut self) -> &mut Self {
        self.gpu.get_mut().change.mark_all();
        self
    }

    /// The rectangle of the image.
    fn rect_i(&self) -> Rect2i {
        Rect2i::new(Vec2i::ZERO, self.image.size())
    }

    /// A mutable view of the part of the image inside `rect` (the part outside of the image is ignored): it marks the cells it
    /// changes.
    pub fn edit_rect<R>(&mut self, rect: Rect2i, f: impl FnOnce(GridViewMut<'_, Self, C, int, 2>) -> R) -> R {
        f(GridViewMut::from_rect_intersect(self, rect))
    }

    /// Sets the pixel at `pos`. `false` when it is outside of the image.
    pub fn set(&mut self, pos: Vec2i, color: C) -> bool {
        match self.get_mut(pos) {
            Some(pixel) => {
                *pixel = color;
                true
            }
            None => false,
        }
    }

    /// Sets the pixels inside `rect` (the part outside of the image is ignored): only this part is uploaded.
    pub fn fill_rect(&mut self, rect: Rect2i, color: C) -> &mut Self
    where
        C: Clone,
    {
        let rect = rect.intersect_or_empty(self.rect_i());
        for y in rect.pos.y..rect.pos.y + rect.size.y {
            for x in rect.pos.x..rect.pos.x + rect.size.x {
                self.image[vec2i(x, y)] = color.clone();
            }
        }
        self.gpu.get_mut().change.mark_rect(rect);
        self
    }
}

impl<C> GpuImage<C>
where
    C: GpuPixel,
{
    /// Uploads what changed to the texture, so the next draw doesn't have to. The texture is created the first time, and
    /// again if the size of the image changed: the gpu must be initialized.
    pub fn update(&self) {
        let mut gpu = self.gpu.borrow_mut();
        let size = self.image.size();
        // A texture can't be empty.
        let texture_size = vec2i(Max::max(size.x, 1), Max::max(size.y, 1));

        let up_to_date_size = gpu.texture.as_ref().is_some_and(|texture| texture.size() == texture_size);
        if !up_to_date_size {
            let pixels = match size.area_usize() {
                0 => vec![RgbaU8::new(0, 0, 0, 0)],
                _ => self.image.values().iter().map(GpuPixel::to_gpu_pixel).collect(),
            };
            let rgba = ImageOf::<RgbaU8>::from_vec(texture_size, pixels).expect("one pixel for each position");
            gpu.texture = Some(GpuTexture::from(&rgba));
            gpu.change = DirtyRegion::Clean;
            return;
        }

        let Some(region) = gpu.change.take().region(size) else { return };
        let region = region.intersect_or_empty(self.rect_i());
        if region.size.x <= 0 || region.size.y <= 0 {
            return;
        }
        // The rows of the region from the top one, the order of the texture.
        let mut pixels = Vec::with_capacity(region.size.area_usize());
        for y in (region.pos.y..region.pos.y + region.size.y).rev() {
            for x in region.pos.x..region.pos.x + region.size.x {
                pixels.push(self.image[vec2i(x, y)].to_gpu_pixel());
            }
        }
        let texture = gpu.texture.as_ref().expect("the texture exists with the right size");
        let written = texture.write_pixels(region, &pixels);
        debug_assert!(written, "the region is inside the texture");
    }
}

/// The texture of the image, updated if the image changed: the gpu must be initialized.
///
/// The same texture while the image keeps its size: drawing it doesn't create anything.
impl<C> GetGpuTexture for GpuImage<C>
where
    C: GpuPixel,
{
    fn gpu_texture(&self) -> GpuTexture {
        self.update();
        self.gpu.borrow().texture.clone_handle().expect("update creates the texture")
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
        Self::new(self.image.clone())
    }
}
impl<C> std::fmt::Debug for GpuImage<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let gpu = self.gpu.borrow();
        f.debug_struct("GpuImage")
            .field("size", &self.image.size())
            .field("change", &gpu.change)
            .field("texture", &gpu.texture.is_some())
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
        image.image
    }
}

#[cfg(feature = "serde")]
impl<C> Serialize for GpuImage<C>
where
    ImageOf<C>: Serialize,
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
    ImageOf<C>: Save,
{
    fn save_custom_extensions() -> impl Iterator<Item = &'static extension> {
        ImageOf::<C>::save_custom_extensions()
    }

    fn save_to_writer_with_custom_extension<'ext, W>(&self, writer: W, extension: Option<&'ext extension>) -> EncodeResult<hexga::encoding::DeducedExtension<'ext>>
    where
        W: std::io::Write,
    {
        self.image.save_to_writer_with_custom_extension(writer, extension)
    }
}

impl<C> Deref for GpuImage<C> {
    type Target = ImageOf<C>;
    fn deref(&self) -> &Self::Target {
        &self.image
    }
}
/// The whole image is uploaded again: see [`GpuImage::fill_rect`] and the views to upload a part.
impl<C> DerefMut for GpuImage<C> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.gpu.get_mut().change.mark_all();
        &mut self.image
    }
}

impl<C> IsDirty for GpuImage<C> {
    /// Something changed since the texture was updated.
    fn is_dirty(&self) -> bool {
        self.gpu.borrow().change.is_dirty()
    }
}
/// Dirty is everything, undirty is nothing: the texture is considered up to date.
impl<C> SetDirty for GpuImage<C> {
    fn set_dirty(&mut self, used: bool) -> &mut Self {
        self.gpu.get_mut().change.set_dirty(used);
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
// Like the grid: keeps the cells inside the rectangle, they move so it starts at zero. Everything moves, or the size
// changes: everything is uploaded again.
impl<C: Clone> SetPosition<int, 2> for GpuImage<C> {
    fn set_pos(&mut self, pos: Vec2i) -> bool {
        let changed = self.image.set_pos(pos);
        if changed {
            self.mark_all();
        }
        changed
    }
}
impl<C: Clone> SetSize<int, 2> for GpuImage<C> {
    fn set_size(&mut self, size: Vec2i) -> bool {
        let changed = self.image.set_size(size);
        if changed {
            self.mark_all();
        }
        changed
    }
}
impl<C: Clone> SetRectangle<int, 2> for GpuImage<C> {
    fn set_rect(&mut self, rect: Rect2i) -> bool {
        let changed = self.image.set_rect(rect);
        if changed {
            self.mark_all();
        }
        changed
    }
    unsafe fn set_rect_unchecked(&mut self, rect: Rect2i) {
        unsafe { self.image.set_rect_unchecked(rect) };
        self.mark_all();
    }
}
impl<C> Length for GpuImage<C> {
    fn len(&self) -> usize {
        self.image.len()
    }
}

/// The image is a grid, with the layout of an image. Its cells are the ones of the image, a mutable access remembers where.
impl<C> IGrid<C, int, 2> for GpuImage<C> {
    type WithType<U> = GpuImage<U>;
    type Allocator = <ImageOf<C> as IGrid<C, int, 2>>::Allocator;
    type Bijection = <ImageOf<C> as IGrid<C, int, 2>>::Bijection;

    fn allocator(&self) -> &Self::Allocator {
        self.image.allocator()
    }

    fn values(&self) -> &[C] {
        self.image.values()
    }
    /// The change can be anywhere: everything is uploaded again.
    fn values_mut(&mut self) -> &mut [C] {
        self.gpu.get_mut().change.mark_all();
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

// The cells: the same as the ones of the image, and a mutable access remembers the pixel.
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
        let pos = pos.into();
        let pixel = GetMut::get_mut(&mut self.image, pos)?;
        self.gpu.get_mut().change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        Some(pixel)
    }
    unsafe fn get_unchecked_mut<'a>(&'a mut self, pos: P) -> Self::RefMut<'a>
    where
        Self::OutputMut: 'a,
    {
        let pos = pos.into();
        self.gpu.get_mut().change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        unsafe { GetMut::get_unchecked_mut(&mut self.image, pos) }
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
        let pos = pos.into();
        let pixel = TryGetMut::try_get_mut(&mut self.image, pos)?;
        self.gpu.get_mut().change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        Ok(pixel)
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
        let positions = positions.map(Into::into);
        let pixels = GetManyMut::try_get_many_mut(&mut self.image, positions)?;
        let change = &mut self.gpu.get_mut().change;
        for pos in positions {
            change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        }
        Ok(pixels)
    }

    fn get_many_mut<'a, const N2: usize>(&'a mut self, positions: [P; N2]) -> Option<[Self::RefMut<'a>; N2]>
    where
        Self::OutputMut: 'a,
    {
        let positions = positions.map(Into::into);
        let pixels = GetManyMut::get_many_mut(&mut self.image, positions)?;
        let change = &mut self.gpu.get_mut().change;
        for pos in positions {
            change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        }
        Some(pixels)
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
        let pos = pos.into();
        let pixel = &mut self.image[pos];
        self.gpu.get_mut().change.mark_rect(Rect2i::new(pos, Vec2i::ONE));
        pixel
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

// Mapping the image: it is a new image, uploaded again.
impl<C> Map for GpuImage<C> {
    type Item = C;
    fn map<F>(mut self, f: F) -> Self
    where
        F: FnMut(C) -> C,
    {
        self.image = Map::map(self.image, f);
        self.mark_all();
        self
    }
}
impl<C> MapInto for GpuImage<C> {
    type Item = C;
    type WithType<R> = GpuImage<R>;
    fn map_into<F, R>(self, f: F) -> GpuImage<R>
    where
        F: FnMut(C) -> R,
    {
        GpuImage::new(MapInto::map_into(self.image, f))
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
        GpuImage::new(MapZipInto::map_zip_into(this.map(|image| image.image), f))
    }
}
impl<C> ParMap for GpuImage<C> {
    fn par_map<F>(mut self, f: F) -> Self
    where
        F: Fn(C) -> C + Sync,
        C: Send,
    {
        self.image = ParMap::par_map(self.image, f);
        self.mark_all();
        self
    }
}
impl<C> ParMapInto for GpuImage<C> {
    fn par_map_into<F, R>(self, f: F) -> GpuImage<R>
    where
        F: Fn(C) -> R + Sync,
        R: Send,
        C: Send,
    {
        GpuImage::new(ParMapInto::par_map_into(self.image, f))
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
        GpuImage::new(ParMapZipInto::par_map_zip_into(this.map(|image| image.image), f))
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
    fn region(pos: Vec2i, size: Vec2i) -> DirtyRegion {
        DirtyRegion::Region(Rect2i::new(pos, size))
    }

    #[test]
    fn a_new_image_is_not_marked_and_the_edits_remember_where() {
        let mut image = image(vec2i(8, 8));
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);
        assert!(!image.is_dirty());

        image.fill_rect(Rect2i::new(vec2i(6, 6), vec2i(5, 5)), RED);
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
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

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

        image.undirty();
        image.edit_rect(Rect2i::new(vec2i(6, 0), vec2i(10, 2)), |mut view| view.for_each_cells_mut(|(_, pixel)| *pixel = RED));
        assert_eq!(image.dirty_region(), region(vec2i(6, 0), vec2i(2, 2)), "the part outside of the image is ignored");
    }

    #[test]
    fn what_can_not_tell_where_it_changes_marks_everything() {
        let mut image = image(vec2i(4, 4));
        image.values_mut();
        assert_eq!(image.dirty_region(), DirtyRegion::All);

        image.set_dirty(false);
        assert!(!image.is_dirty());
        image.deref_mut();
        assert_eq!(image.dirty_region(), DirtyRegion::All);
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
        assert_eq!(image.dirty_region(), DirtyRegion::All);

        image.undirty();
        assert!(!image.set_size(vec2i(9, 9)), "an image can only shrink");
        assert_eq!(image.dirty_region(), DirtyRegion::Clean, "nothing changed");
        assert!(image.resize(vec2i(2, 2)));
        assert_eq!(image.dirty_region(), DirtyRegion::All);

        image.undirty();
        image.crop(Rect2i::new(vec2i(1, 1), vec2i(5, 5)));
        assert_eq!(image.size(), vec2i(1, 1));
        assert_eq!(image.dirty_region(), DirtyRegion::All);
    }

    #[test]
    fn a_clone_has_its_own_texture() {
        let mut original = image(vec2i(3, 3));
        original.set(vec2i(0, 0), RED);
        let clone = original.clone();
        assert_eq!(clone.dirty_region(), DirtyRegion::Clean);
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
            assert_eq!(loaded.dirty_region(), DirtyRegion::Clean);
            assert!(loaded.gpu.borrow().texture.is_none());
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
        assert_eq!(built.dirty_region(), DirtyRegion::Clean);
        assert_eq!(built.view().subgrid(Rect2i::new(vec2i(1, 0), vec2i(2, 2))).size(), vec2i(2, 2));
    }

    #[test]
    fn mapping_gives_a_new_image() {
        let mut image = image(vec2i(2, 2));
        image.set(vec2i(1, 1), RED);
        let mapped = image.clone().map_into(|c| c.r);
        assert_eq!(mapped[vec2i(1, 1)], 255);
        assert_eq!(mapped.dirty_region(), DirtyRegion::Clean);
        let same = Map::map(image, |c| RgbaU8::new(c.g, c.g, c.g, 255));
        assert_eq!(same[vec2i(1, 1)], BLACK);
        assert_eq!(same.dirty_region(), DirtyRegion::All);
    }

    #[test]
    fn a_sampled_image_dereferences_to_the_image() {
        let mut sampled = Sampled::new(image(vec2i(3, 3)), Sampler::NEAREST);
        sampled.fill_rect(Rect2i::new(vec2i(1, 1), Vec2i::ONE), RED);
        assert_eq!(sampled.dirty_region(), region(vec2i(1, 1), Vec2i::ONE));
        assert_eq!(sampled.size(), vec2i(3, 3));
        assert_eq!(sampled.rect().size, vec2i(3, 3));
        assert_eq!(sampled.sampler, Sampler::NEAREST);
    }

    #[cfg(feature = "gpu_backend_noop")]
    #[test]
    fn an_image_can_tell_the_region_that_changed_itself() {
        let mut image = ImageOf::<RgbaU8>::new_uniform(vec2i(8, 8), BLACK).with_policy(DirtyRegion::default());
        assert_eq!(*image.policy(), DirtyRegion::Clean);
        let _ = image[vec2i(0, 0)];
        assert_eq!(*image.policy(), DirtyRegion::Clean);

        image[vec2i(1, 2)] = RED;
        image[vec2i(4, 3)] = RED;
        assert_eq!(*image.policy(), region(vec2i(1, 2), vec2i(4, 2)));
        // A cropped view marks the cells it changes.
        *image.policy_mut() = DirtyRegion::Clean;
        {
            let mut view = image.view_mut();
            view.crop(Rect2i::new(vec2i(5, 5), vec2i(2, 1)));
            view.for_each_cells_mut(|(_, pixel)| *pixel = RED);
        }
        assert_eq!(*image.policy(), region(vec2i(5, 5), vec2i(2, 1)));
        image.values_mut();
        assert_eq!(*image.policy(), DirtyRegion::All);
    }

    #[cfg(feature = "gpu_backend_noop")]
    #[test]
    fn the_texture_is_created_once_then_updated() {
        crate::buffer::buffer::tests::init_gpu();
        let mut image = image(vec2i(4, 3));
        let texture = image.gpu_texture();
        assert_eq!(texture.size(), vec2i(4, 3));
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

        image.fill_rect(Rect2i::new(vec2i(1, 1), vec2i(2, 1)), RED);
        assert!(image.is_dirty());
        // Same texture, only updated.
        assert_eq!(image.gpu_texture(), texture);
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

        // Another size: another texture.
        *image = ImageOf::new_uniform(vec2i(2, 2), BLACK);
        let resized = image.gpu_texture();
        assert_eq!(resized.size(), vec2i(2, 2));
        assert_ne!(resized, texture);

        // An empty image still has a texture.
        *image = ImageOf::default();
        assert_eq!(image.gpu_texture().size(), Vec2i::ONE);

        // Read with a sampler.
        let sampled = Sampled::new(self::image(vec2i(2, 2)), Sampler::NEAREST);
        assert_eq!(sampled.gpu_texture().size(), vec2i(2, 2));
    }
}
