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

/// What lives on the gpu: filled when drawing.
#[derive(Debug, Default)]
struct GpuImageState {
    change: DirtyRegion,
    texture: Option<Texture>,
}

/// An image shown by a texture: when the image changes, only the part that changed is uploaded to the gpu, before it is
/// used (see [`Self::texture`]).
///
/// Change the image with [`Self::fill_rect`], [`Self::set`], [`Self::edit_rect`], or the cells ([`GetMut`], [`IndexMut`]):
/// they remember where. Anything else that changes the image (the [`DerefMut`], [`Self::view_mut`](ISpatialGetViewMut::view_mut)...)
/// uploads all of it.
///
/// A position is the one of the image: the pixel `(0, 0)` is its bottom left one. Drawn, it is on its own rectangle
/// (see [`GetRectangle`]): one unit for each pixel.
pub struct GpuImage<C = ColorU8> {
    image: ImageOf<C>,
    sampler: Sampler,
    // Updated when drawing, so also with a shared reference.
    gpu: RefCell<GpuImageState>,
}

impl<C> GpuImage<C> {
    pub fn new(image: ImageOf<C>) -> Self {
        Self {
            image,
            sampler: Sampler::NEAREST,
            gpu: RefCell::new(GpuImageState::default()),
        }
    }

    pub fn image(&self) -> &ImageOf<C> {
        &self.image
    }
    pub fn into_image(self) -> ImageOf<C> {
        self.image
    }

    /// How the texture is read: [`Sampler::NEAREST`] by default, to see the pixels.
    pub fn sampler(&self) -> Sampler {
        self.sampler
    }
    pub fn set_sampler(&mut self, sampler: Sampler) -> &mut Self {
        self.sampler = sampler;
        if let Some(texture) = &mut self.gpu.get_mut().texture {
            texture.set_sampler(sampler);
        }
        self
    }
    pub fn with_sampler(mut self, sampler: Sampler) -> Self {
        self.set_sampler(sampler);
        self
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

    /// Changes the pixels inside `rect` (the part outside of the image is ignored) with `f`: only this part is uploaded.
    ///
    /// The view starts at the bottom left of the part, and can't leave it.
    pub fn edit_rect<R>(&mut self, rect: Rect2i, f: impl FnOnce(GridViewMut<'_, ImageOf<C>, C, int, 2>) -> R) -> R {
        let rect = rect.intersect_or_empty(self.rect_i());
        self.gpu.get_mut().change.mark_rect(rect);
        f(GridViewMut::from_rect_intersect(&mut self.image, rect))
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
    /// The texture of the image, updated if the image changed: the gpu must be initialized.
    ///
    /// The same texture while the image keeps its size: drawing it doesn't create anything.
    pub fn texture(&self) -> Texture {
        self.update();
        self.gpu.borrow().texture.clone().expect("update creates the texture")
    }

    /// Uploads what changed to the texture, so the next draw doesn't have to. The texture is created the first time,
    /// and again if the size of the image changed.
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
            gpu.texture = Some(Texture::new(GpuTexture::from(&rgba), self.sampler));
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
        let written = texture.gpu_texture().write_pixels(region, &pixels);
        debug_assert!(written, "the region is inside the texture");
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
        Self::new(self.image.clone()).with_sampler(self.sampler)
    }
}
impl<C> std::fmt::Debug for GpuImage<C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let gpu = self.gpu.borrow();
        f.debug_struct("GpuImage")
            .field("size", &self.image.size())
            .field("sampler", &self.sampler)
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

impl<C> Deref for GpuImage<C> {
    type Target = ImageOf<C>;
    fn deref(&self) -> &Self::Target {
        &self.image
    }
}
/// The whole image is uploaded again: see [`GpuImage::fill_rect`] and [`GpuImage::edit_rect`] to upload a part.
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
impl<C> Length for GpuImage<C> {
    fn len(&self) -> usize {
        self.image.len()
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
        = GridView<'a, ImageOf<C>, C, int, 2>
    where
        Self: 'a,
        C: 'a;
    fn view<'a>(&'a self) -> Self::View<'a> {
        GridView::new(&self.image)
    }
}
/// The view can't tell what it changes: the whole image is uploaded again. See [`GpuImage::edit_rect`].
impl<C> ISpatialGetViewMut<Vec2i, C, Rect2i, int, 2> for GpuImage<C> {
    type ViewMut<'a>
        = GridViewMut<'a, ImageOf<C>, C, int, 2>
    where
        Self: 'a,
        C: 'a;
    fn view_mut<'a>(&'a mut self) -> Self::ViewMut<'a> {
        self.gpu.get_mut().change.mark_all();
        GridViewMut::new(&mut self.image)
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
        GpuImage::new(MapInto::map_into(self.image, f)).with_sampler(self.sampler)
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
        // The sampler of the first one.
        let sampler = this.first().map_or(Sampler::NEAREST, |image| image.sampler);
        GpuImage::new(MapZipInto::map_zip_into(this.map(|image| image.image), f)).with_sampler(sampler)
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
        GpuImage::new(ParMapInto::par_map_into(self.image, f)).with_sampler(self.sampler)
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
        let sampler = this.first().map_or(Sampler::NEAREST, |image| image.sampler);
        GpuImage::new(ParMapZipInto::par_map_zip_into(this.map(|image| image.image), f)).with_sampler(sampler)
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

    #[test]
    fn a_new_image_is_not_marked_and_the_edits_remember_where() {
        let mut image = image(vec2i(8, 8));
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);
        assert!(!image.is_dirty());

        image.fill_rect(Rect2i::new(vec2i(6, 6), vec2i(5, 5)), RED);
        // The part outside of the image is not part of the region.
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(6, 6), vec2i(2, 2))));
        assert_eq!(image[vec2i(7, 7)], RED);
        assert_eq!(image[vec2i(5, 5)], BLACK);

        // The region is the smallest rectangle around every edit.
        assert!(image.set(vec2i(1, 2), RED));
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(1, 2), vec2i(7, 6))));
        assert!(!image.set(vec2i(8, 0), RED), "outside of the image");
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(1, 2), vec2i(7, 6))));
    }

    #[test]
    fn only_a_mutable_access_marks_a_cell() {
        let mut image = image(vec2i(4, 4));
        let _ = image[vec2i(1, 1)];
        let _ = image.get(vec2i(2, 2));
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

        image[vec2i(3, 0)] = RED;
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(3, 0), Vec2i::ONE)));
        assert!(image.get_mut(vec2i(4, 4)).is_none());
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(3, 0), Vec2i::ONE)));

        let [a, b] = image.get_many_mut([vec2i(0, 3), vec2i(1, 3)]).unwrap();
        (*a, *b) = (RED, RED);
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(0, 0), vec2i(4, 4))));
    }

    #[test]
    fn an_edit_that_can_not_tell_where_marks_everything() {
        let mut image = image(vec2i(4, 4));
        let _ = image.view_mut();
        assert_eq!(image.dirty_region(), DirtyRegion::All);

        image.set_dirty(false);
        assert!(!image.is_dirty());
        image.deref_mut();
        assert_eq!(image.dirty_region(), DirtyRegion::All);

        image.undirty();
        image.edit_rect(Rect2i::new(vec2i(1, 1), vec2i(2, 2)), |mut view| {
            view.for_each_cells_mut(|(_, pixel)| *pixel = RED);
        });
        assert_eq!(image.dirty_region(), DirtyRegion::Region(Rect2i::new(vec2i(1, 1), vec2i(2, 2))));
        assert_eq!(image[vec2i(1, 2)], RED);
        assert_eq!(image[vec2i(0, 0)], BLACK);
        assert_eq!(image[vec2i(3, 3)], BLACK);
    }

    #[test]
    fn a_clone_has_its_own_texture() {
        let mut original = image(vec2i(3, 3));
        original.set(vec2i(0, 0), RED);
        let clone = original.clone();
        assert_eq!(clone.dirty_region(), DirtyRegion::Clean);
        assert_eq!(clone[vec2i(0, 0)], RED);
        assert_eq!(clone.sampler(), original.sampler());
    }

    #[test]
    fn it_is_a_grid() {
        let image = image(vec2i(5, 3));
        assert_eq!(image.size(), vec2i(5, 3));
        assert_eq!(image.pos(), Vec2i::ZERO);
        assert_eq!(image.len(), 15);
        assert_eq!(image.view().size(), vec2i(5, 3));
        assert_eq!(image.rect().size, vec2i(5, 3));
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

    #[cfg(feature = "gpu_backend_noop")]
    #[test]
    fn the_texture_is_created_once_then_updated() {
        crate::buffer::buffer::tests::init_gpu();
        let mut image = image(vec2i(4, 3));
        let texture = image.texture();
        assert_eq!(texture.size(), vec2i(4, 3));
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

        image.fill_rect(Rect2i::new(vec2i(1, 1), vec2i(2, 1)), RED);
        assert!(image.is_dirty());
        // Same texture, only updated.
        assert_eq!(image.texture(), texture);
        assert_eq!(image.dirty_region(), DirtyRegion::Clean);

        // Another size: another texture.
        **&mut image = ImageOf::new_uniform(vec2i(2, 2), BLACK);
        let resized = image.texture();
        assert_eq!(resized.size(), vec2i(2, 2));
        assert_ne!(resized, texture);

        // An empty image still has a texture.
        **&mut image = ImageOf::default();
        assert_eq!(image.texture().size(), Vec2i::ONE);
    }
}
