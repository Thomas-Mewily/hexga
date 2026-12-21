use super::atlas::TEXTURE_PACKER;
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
    /// What is in its pages: [`TexturePackerExt::snapshot`].
    pub struct TexturePacker;
);

impl TexturePacker {
    /// The [`TexturePackerExt::texture_page_size`] when it is not set: big enough for many small textures, small enough for
    /// every gpu. Smaller on the web and on mobile, where the memory of the gpu is shared and scarcer: 2048 there, 4096
    /// elsewhere.
    pub const DEFAULT_TEXTURE_PAGE_SIZE: int = if cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios")) { 2048 } else { 4096 };
}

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

/// What [`TexturePackerExt::set_texture_page_size`] set: `0` while it is not set (the default size then).
static TEXTURE_PAGE_SIZE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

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
    /// The size of the pages of the atlases made from now on, the same for each format (the pages made before keep theirs,
    /// see [`TexturePackerExt::set_texture_page_size`]). A texture bigger than half of it, on any axis, has its own
    /// gpu texture.
    ///
    /// # Panics
    /// When the gpu is not initialized: the size depends on its limits.
    fn page_size(&self) -> Vec2i {
        // Before the lock: a panic with it held would poison the atlas.
        assert!(Gpu::is_init(), "The Gpu was not initialized");
        TEXTURE_PACKER.get_mut().page_size()
    }

    /// How many pages (gpu textures) the atlases have now, for all the formats (see [`TexturePackerExt::snapshot`]).
    fn page_len(&self) -> usize {
        TEXTURE_PACKER.get_mut().page_len()
    }
}

/// What to set up for the [`TexturePacker`].
pub trait TexturePackerExt {
    /// Changes how the size of the pages is chosen: they are square, and `side` gives the side from the largest side of a
    /// texture that the gpu can make (`max_texture_dimension_2d`), whatever it returns is kept between `1` and this largest
    /// side. `side` is called each time a page is made, with the gpu initialized. By default, it is
    /// [`Self::texture_page_size`], unless the gpu can't make it: prefer [`Self::set_texture_page_size`] for a fixed size.
    ///
    /// It can be called before the gpu is initialized. It fails with [`AtlasInUse`] once a texture is in the atlas, so do it at
    /// the start (without any, the pages that are kept, the last one of each format, are dropped). `side` must not panic: it
    /// is called with the atlas locked.
    ///
    /// ```ignore
    /// TexturePacker.set_page_size(|max_texture_dimension_2d| std::cmp::min(max_texture_dimension_2d, 1024)).unwrap();
    /// ```
    fn set_page_size(self, side: impl Fn(int) -> int + Send + 'static) -> Result<(), AtlasInUse>;

    /// The side of the pages made from now on, unless the gpu can't make it: the one set by [`Self::set_texture_page_size`],
    /// or [`TexturePacker::DEFAULT_TEXTURE_PAGE_SIZE`] while it is not set (2048
    /// on the web and on mobile, 4096 elsewhere). See [`Pages::page_size`] for the size the next pages will really have.
    fn texture_page_size() -> int;

    /// Sets [`Self::texture_page_size`], at any time: only for the pages made from now on, the ones that exist keep their
    /// size, and so do their textures. At least `1`. Doesn't need the gpu:
    ///
    /// ```ignore
    /// TexturePacker::set_texture_page_size(1024);
    /// ```
    fn set_texture_page_size(size: int);

    /// Every gpu texture of the textures, now: the pages of the atlases, and the own gpu textures of the textures that are
    /// not in one (see [`TexturePage`]), by id. To see how they are packed (ex: [`TexturePackerSnapshot::to_html`]).
    fn snapshot(self) -> TexturePackerSnapshot;

    /// The ids of the pages of [`Self::snapshot`], from the oldest: the ones that [`Self::page`] knows now.
    fn page_ids(self) -> Vec<TexturePageID>;

    /// The page `id`, if it still exists (see [`Self::page_ids`]).
    fn page(self, id: TexturePageID) -> Option<TexturePage>;
}
impl TexturePackerExt for TexturePacker {
    fn set_page_size(self, side: impl Fn(int) -> int + Send + 'static) -> Result<(), AtlasInUse> {
        TEXTURE_PACKER.get_mut().set_page_size(side)
    }

    fn texture_page_size() -> int {
        match TEXTURE_PAGE_SIZE.load(std::sync::atomic::Ordering::Relaxed) {
            0 => TexturePacker::DEFAULT_TEXTURE_PAGE_SIZE,
            size => size as int,
        }
    }

    fn set_texture_page_size(size: int) {
        TEXTURE_PAGE_SIZE.store(Ord::max(size, 1) as usize, std::sync::atomic::Ordering::Relaxed);
    }

    fn snapshot(self) -> TexturePackerSnapshot {
        TexturePackerSnapshot { pages: TEXTURE_PACKER.get_mut().pages() }
    }

    fn page_ids(self) -> Vec<TexturePageID> {
        self.snapshot().pages.into_iter().map(|page| page.id).collect()
    }

    fn page(self, id: TexturePageID) -> Option<TexturePage> {
        self.snapshot().only(id).pages.pop()
    }
}
