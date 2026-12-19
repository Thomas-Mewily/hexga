use super::experimental::TEXTURE_PACKER;
use super::*;
use hexga::packing::{PackError, PackID, Packed, Pages};

singleton_zst!(
    /// The atlas that packs the [`Texture`] together: access to the one and only texture packer.
    ///
    /// There is an atlas for each texture format ([`TextureFormat`], the one of the texel of a [`GpuPixel`]): its pages are
    /// [`GpuTexture`]s, created when needed and dropped when the last texture in them is dropped (the last page of an atlas is
    /// kept). The rectangles of the textures are found by [`Packers`](hexga::packing::Packers) (a
    /// [`GuillotineAllocator`](hexga::packing::GuillotineAllocator) for each page).
    ///
    /// It is an allocator of textures: [`AllocFromLayout`] with a [`TextureLayout`] (what to allocate), and [`DeallocFromLayout`]
    /// with the [`PackID`] (where it is). [`Texture`] does it for you, this is for what needs a place in the atlas
    /// without being a [`Texture`]. The gpu must be initialized.
    ///
    /// Its pages are [`Pages`]: their size (see [`TexturePackerExt::set_page_size`] to change it) and how many there are now.
    /// The atlas itself, with the pages of each format, is [`TEXTURE_PACKER`](experimental::TEXTURE_PACKER).
    pub struct TexturePacker;
);

impl std::fmt::Debug for TexturePacker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TexturePacker")
    }
}

/// What to allocate in the [`TexturePacker`]: a rectangle of `size` pixels, of the color precision of `format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureLayout {
    pub size: Vec2i,
    pub format: TextureFormat,
}

/// A rectangle allocated by the [`TexturePacker`].
#[derive(Clone, Debug)]
pub struct PackedTexture {
    /// The page: it has other textures.
    pub raw: GpuTexture,
    pub packed: Packed,
}
impl PackedTexture {
    /// To give it back: [`DeallocFromLayout::dealloc_layout`], with the layout it was allocated with.
    pub fn id(&self) -> PackID {
        self.packed.id()
    }
}

/// The [`TexturePacker`] has textures in its pages: they have the size they were made with, and it can't change until they are
/// dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtlasInUse;
impl std::fmt::Display for AtlasInUse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the texture atlas has textures: the size of its pages can't change")
    }
}
impl std::error::Error for AtlasInUse {}

/// What [`TexturePackerExt::texture_size`] gives, once set (by [`TexturePackerExt::set_texture_size`], or with the default
/// size when the first page is made): only once, it can't change after.
pub(crate) static TEXTURE_SIZE: hexga::singleton::SingletonOnceRw<int> = hexga::singleton::SingletonOnceRw::new();

/// The [`TexturePackerExt::texture_size`] of the [`TexturePacker`] is already chosen (set before, or the default
/// one, kept when the first page was made): it can't change. `size` is the one it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureSizeAlreadySet {
    pub size: int,
}
impl std::fmt::Display for TextureSizeAlreadySet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the texture size of the texture packer is already {}: it can only be set once, before the first texture", self.size)
    }
}
impl std::error::Error for TextureSizeAlreadySet {}

unsafe impl AllocFromLayout<TextureLayout> for TexturePacker {
    type Output = PackedTexture;
    type Error = PackError;

    /// Fails with [`PackError::TooBig`] for a texture bigger than half a page, on any axis: it needs its own gpu texture.
    ///
    /// # Panics
    /// When the gpu is not initialized, or can't make a texture of this format (see [`TextureFormat::assert_supported`]).
    fn alloc_layout(&mut self, layout: TextureLayout) -> Result<PackedTexture, PackError> {
        // Before the lock: a panic with it held would poison the atlas.
        layout.format.assert_supported();
        TEXTURE_PACKER.get_mut().alloc(layout)
    }
}

unsafe impl DeallocFromLayout<TextureLayout, PackID> for TexturePacker {
    /// Fails with [`PackError::NotAllocated`] for something that is not allocated.
    fn dealloc_layout(&mut self, ptr: PackID, layout: TextureLayout) -> Result<(), PackError> {
        let freed = TEXTURE_PACKER.get_mut().dealloc(ptr, layout)?;
        // The gpu texture is dropped outside of the lock.
        drop(freed);
        Ok(())
    }

    /// Allocates the new one, then gives back the old one. When there is no place for the new one, the old one is kept.
    fn realloc_layout(&mut self, ptr: PackID, old_layout: TextureLayout, new_layout: TextureLayout) -> Result<PackedTexture, PackError> {
        let new = self.alloc_layout(new_layout)?;
        self.dealloc_layout(ptr, old_layout)?;
        Ok(new)
    }
}

/// The pages of all the formats: gpu textures.
impl Pages for TexturePacker {
    /// The size of a page of the atlases, the same for each format. A texture bigger than half of it, on any axis, has its own
    /// gpu texture.
    ///
    /// # Panics
    /// When the gpu is not initialized: the size depends on its limits.
    fn page_size(&self) -> Vec2i {
        // Before the lock: a panic with it held would poison the atlas.
        assert!(Gpu::is_init(), "The Gpu was not initialized");
        TEXTURE_PACKER.get_mut().page_size()
    }

    /// How many pages (gpu textures) the atlases have now. The ones of a format are in [`TEXTURE_PACKER`].
    fn page_len(&self) -> usize {
        TEXTURE_PACKER.get_mut().page_len()
    }
}

/// What to set up for the [`TexturePacker`].
pub trait TexturePackerExt {
    /// Changes the size of the pages, see [`TextureAtlas::set_page_size`](experimental::TextureAtlas::set_page_size): `side`
    /// gives the side of a (square) page from the largest side of a texture that the gpu can make.
    ///
    /// It can be called before the gpu is initialized. It fails with [`AtlasInUse`] once a texture is in the atlas, so do it at
    /// the start:
    ///
    /// ```ignore
    /// TexturePacker.set_page_size(|max_texture_dimension_2d| std::cmp::min(max_texture_dimension_2d, 1024)).unwrap();
    /// ```
    fn set_page_size(self, side: impl Fn(int) -> int + Send + 'static) -> Result<(), AtlasInUse>;

    /// The side of the pages, unless the gpu can't make it: the one set by [`Self::set_texture_size`], or
    /// [`TextureAtlas::DEFAULT_TEXTURE_SIZE`](experimental::TextureAtlas::DEFAULT_TEXTURE_SIZE) while it is not set (2048 on
    /// the web and on mobile, 4096 elsewhere). See [`Pages::page_size`] for the size the pages really have.
    fn texture_size(self) -> int;

    /// Sets [`Self::texture_size`]. Only once, before the first texture: it fails with [`TextureSizeAlreadySet`] once it is
    /// set, or once the first page was made with the default one (setting the same size again is fine). Doesn't need the gpu:
    ///
    /// ```ignore
    /// TexturePacker.set_texture_size(1024).unwrap();
    /// ```
    fn set_texture_size(self, size: int) -> Result<(), TextureSizeAlreadySet>;

    /// Every gpu texture of the textures, now: the pages of the atlases, and the own gpu textures of the textures that are
    /// not in one (see [`TexturePage`]), by id. To see how they are packed (ex: [`TexturePackerSnapshot::to_html`]).
    fn snapshot(self) -> TexturePackerSnapshot;

    /// The ids of the pages of [`Self::snapshot`], from the oldest: the ones that [`Self::page`] knows now.
    fn page_ids(self) -> Vec<TexturePageId>;

    /// The page `id`, if it still exists (see [`Self::page_ids`]).
    fn page(self, id: TexturePageId) -> Option<TexturePage>;
}
impl TexturePackerExt for TexturePacker {
    fn set_page_size(self, side: impl Fn(int) -> int + Send + 'static) -> Result<(), AtlasInUse> {
        TEXTURE_PACKER.get_mut().set_page_size(side)
    }

    fn texture_size(self) -> int {
        TEXTURE_SIZE.try_get().ok().copied().unwrap_or(experimental::TextureAtlas::DEFAULT_TEXTURE_SIZE)
    }

    fn set_texture_size(self, size: int) -> Result<(), TextureSizeAlreadySet> {
        use hexga::singleton::SingletonOnceable;
        // The one it has: the new one, unless it was already set.
        let kept = TEXTURE_SIZE.init(size).map_or(size, |kept| *kept);
        if kept == size { Ok(()) } else { Err(TextureSizeAlreadySet { size: kept }) }
    }

    fn snapshot(self) -> TexturePackerSnapshot {
        TexturePackerSnapshot { pages: TEXTURE_PACKER.get_mut().pages() }
    }

    fn page_ids(self) -> Vec<TexturePageId> {
        self.snapshot().pages.into_iter().map(|page| page.id).collect()
    }

    fn page(self, id: TexturePageId) -> Option<TexturePage> {
        self.snapshot().only(id).pages.pop()
    }
}
