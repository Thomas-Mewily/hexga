//! The atlas behind the [`TexturePacker`], for what needs more than it shows: where the pages are, and how many.
use super::*;
use hexga::packing::{PackError, PackID, Packers, Pages};
use std::collections::{BTreeMap, HashMap};

/// Created the first time it is used. It doesn't need the gpu to exist: the size of its pages is chosen when a page is
/// made (see [`TextureAtlas::set_page_size`]), so it can be set up before the gpu is initialized.
///
/// Locked by [`TexturePacker`] for each allocation: don't keep its guard while making a [`Texture`], it would never end.
pub static TEXTURE_PACKER: SingletonLazyMutex<TextureAtlas> = SingletonLazyMutex::new(TextureAtlas::new);

/// The pages of one texture format ([`TextureFormat`]): gpu textures, created when needed and dropped when the last texture in
/// them is dropped (the last page is kept). The place of each texture in the pages is found by [`Packers`] (a
/// [`GuillotineAllocator`](hexga::packing::GuillotineAllocator) for each page).
///
/// A page is a gpu texture: [`Pages::page_len`] says how many there are.
#[derive(Debug)]
pub struct TextureAtlasOf {
    packers: Packers,
    // Indexed like the packers.
    pages: Vec<Option<AtlasPage>>,
}

/// A page of a [`TextureAtlasOf`], and what is in it: to see it (see [`TexturePackerExt::pages`]).
#[derive(Debug)]
struct AtlasPage {
    id: TexturePageId,
    raw: GpuTexture,
    /// The size of the rectangle at each position.
    rects: HashMap<Vec2i, Vec2i>,
}

/// The size of its pages made from now on: the ones made before keep theirs (see [`TexturePackerExt::set_texture_page_size`]).
impl Pages for TextureAtlasOf {
    fn page_size(&self) -> Vec2i {
        self.packers.page_size()
    }

    fn page_len(&self) -> usize {
        self.packers.page_len()
    }
}

/// What the [`TexturePacker`] holds: the pages of each texture format, and the size they have.
///
/// A page is a gpu texture: [`Pages::page_len`] says how many there are for all the formats, and [`Get`] gives the atlas of a
/// format ([`TextureAtlasOf`]) when it has one.
pub struct TextureAtlas {
    /// The side of a page, from the largest side of a texture that the gpu can make.
    side: Box<dyn Fn(int) -> int + Send>,
    atlases: HashMap<TextureFormat, TextureAtlasOf>,
    /// The textures that have a place in a page.
    live: usize,
    /// The id of the next gpu texture (see [`TexturePage::id`]).
    next_id: TexturePageId,
    /// The gpu textures of the textures too big for a page, by id: to see them with the pages.
    own: BTreeMap<TexturePageId, GpuTexture>,
}

impl TextureAtlas {
    /// The [`TexturePackerExt::texture_page_size`] when it is not set: big enough for many small textures, small enough for every
    /// gpu. Smaller on the web and on mobile, where the memory of the gpu is shared and scarcer: 2048 there, 4096 elsewhere.
    pub const DEFAULT_TEXTURE_SIZE: int = if cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios")) { 2048 } else { 4096 };

    pub(crate) fn new() -> Self {
        Self { side: Box::new(Self::default_page_side), atlases: HashMap::new(), live: 0, next_id: 1, own: BTreeMap::new() }
    }

    fn default_page_side(max_texture_dimension_2d: int) -> int {
        std::cmp::min(<TexturePacker as TexturePackerExt>::texture_page_size(), max_texture_dimension_2d)
    }

    /// Changes the size of the pages: they are square, and `side` gives the side from the largest side of a texture that the gpu
    /// can make (`max_texture_dimension_2d`), whatever it returns is kept between `1` and this largest side. A texture bigger than
    /// half a page, on any axis, doesn't go in the atlas: it has its own gpu texture. `side` is called each time a page is
    /// made, with the gpu initialized (not before): so it can be set up before the gpu exists. By default, it is
    /// [`TexturePackerExt::texture_page_size`], unless the gpu can't make it.
    ///
    /// Fails with [`AtlasInUse`] while a texture has a place in a page: they have the old size. Without any, the pages that are
    /// kept (the last one of each format) are dropped.
    ///
    /// `side` must not panic: it is called with the atlas locked.
    pub fn set_page_size(&mut self, side: impl Fn(int) -> int + Send + 'static) -> Result<(), AtlasInUse> {
        if self.live > 0 {
            return Err(AtlasInUse);
        }
        self.side = Box::new(side);
        self.atlases.clear();
        Ok(())
    }

    /// The position in a page of `page_size` of a rectangle of `size` at `pos` in its packer, or the other way around.
    ///
    /// The packers fill their pages from their position `0`: it is the top of the page, so that the textures are packed from
    /// the top left corner, left to right then top to bottom (like text). The position of a texture is the one of an image:
    /// y goes up, from the bottom of the page.
    fn flip_y(pos: Vec2i, size: Vec2i, page_size: Vec2i) -> Vec2i {
        vec2i(pos.x, page_size.y - pos.y - size.y)
    }

    /// A place for `layout`, in a page of its format: the page is made when there is none with room, of the size the pages
    /// have now (see [`Pages::page_size`]). The pages made before keep theirs.
    pub(crate) fn alloc(&mut self, layout: TextureLayout) -> Result<PackedTexture, PackError> {
        let new_page_size = self.page_size();
        let atlas = self.atlases.entry(layout.format).or_insert_with(|| TextureAtlasOf { packers: Packers::with_size_policy(new_page_size), pages: Vec::new() });
        // Only for the pages made from now on.
        if atlas.packers.page_size() != new_page_size {
            atlas.packers.set_size_policy(new_page_size);
        }

        let mut packed = atlas.packers.alloc_layout(layout.size)?;
        if atlas.pages.len() <= packed.packer {
            atlas.pages.resize_with(packed.packer + 1, || None);
        }
        // The size of its page: an existing one, or a new one.
        let page_size = atlas.pages[packed.packer].as_ref().map_or(new_page_size, |page| page.raw.size());
        packed.rect.pos = Self::flip_y(packed.rect.pos, packed.rect.size, page_size);
        let next_id = &mut self.next_id;
        let page = atlas.pages[packed.packer].get_or_insert_with(|| {
            let id = *next_id;
            *next_id += 1;
            AtlasPage { id, raw: GpuTexture::new(page_size, layout.format), rects: HashMap::new() }
        });
        page.rects.insert(packed.rect.pos, packed.rect.size);
        let raw = page.raw.clone_handle();
        self.live += 1;
        Ok(PackedTexture { raw, packed })
    }

    /// Gives back the place of `layout`. The page is returned when it was the last texture in it: to drop it without the lock.
    pub(crate) fn dealloc(&mut self, ptr: PackID, layout: TextureLayout) -> Result<Option<GpuTexture>, PackError> {
        let atlas = self.atlases.get_mut(&layout.format).ok_or(PackError::NotAllocated)?;
        // The pages can have different sizes (see `alloc`).
        let page_size = atlas.pages.get(ptr.packer).and_then(Option::as_ref).ok_or(PackError::NotAllocated)?.raw.size();
        atlas.packers.dealloc_layout(PackID { pos: Self::flip_y(ptr.pos, layout.size, page_size), ..ptr }, layout.size)?;
        self.live -= 1;
        if let Some(Some(page)) = atlas.pages.get_mut(ptr.packer) {
            page.rects.remove(&ptr.pos);
        }
        Ok(if atlas.packers.has_packer(ptr.packer) { None } else { atlas.pages.get_mut(ptr.packer).and_then(Option::take).map(|page| page.raw) })
    }

    /// Keeps a handle of the own gpu texture of a texture too big for a page, to see it with the pages. Returns its id, to
    /// [`Self::forget_own`] it when the texture is dropped.
    pub(crate) fn remember_own(&mut self, raw: &GpuTexture) -> TexturePageId {
        let id = self.next_id;
        self.next_id += 1;
        self.own.insert(id, raw.clone_handle());
        id
    }

    /// The handle kept by [`Self::remember_own`]: returned to drop it without the lock.
    pub(crate) fn forget_own(&mut self, id: TexturePageId) -> Option<GpuTexture> {
        self.own.remove(&id)
    }

    /// The gpu textures of the [`TexturePacker`], by id: the pages of the atlases and the own gpu textures of the textures too
    /// big for one.
    pub fn pages(&self) -> Vec<TexturePage> {
        let mut pages: Vec<TexturePage> = self
            .atlases
            .iter()
            .flat_map(|(&format, atlas)| {
                atlas.pages.iter().flatten().map(move |page| {
                    let mut textures: Vec<Rect2i> = page.rects.iter().map(|(&pos, &size)| Rect2i::new(pos, size)).collect();
                    // From the top left, like they are packed.
                    textures.sort_by_key(|rect| (std::cmp::Reverse(rect.pos.y + rect.size.y), rect.pos.x));
                    TexturePage { id: page.id, format, atlased: true, textures, raw: page.raw.clone_handle() }
                })
            })
            .chain(self.own.iter().filter_map(|(&id, raw)| {
                let format = TextureFormat::try_from(raw.lib_wgpu.format()).ok()?;
                Some(TexturePage { id, format, atlased: false, textures: vec![Rect2i::new(Vec2i::ZERO, raw.size())], raw: raw.clone_handle() })
            }))
            .collect();
        pages.sort_by_key(|page| page.id);
        pages
    }
}

/// The size of the pages made from now on, the same for all the formats (the pages made before keep theirs). It needs the
/// gpu: the size is chosen from its limits, so the gpu must be initialized (check it before locking the atlas: a panic with
/// the lock held poisons it).
impl Pages for TextureAtlas {
    fn page_size(&self) -> Vec2i {
        let max = std::cmp::max(Gpu.device().limits().max_texture_dimension_2d as int, 1);
        Vec2i::splat(Ord::clamp((self.side)(max), 1, max))
    }

    /// All the pages of all the formats.
    fn page_len(&self) -> usize {
        self.atlases.values().map(|atlas| atlas.page_len()).sum()
    }
}

/// The atlas of a format, when a texture of this format was made.
impl CollectionIndex<TextureFormat> for TextureAtlas {
    type Output = TextureAtlasOf;
    type Ref<'a>
        = &'a TextureAtlasOf
    where
        Self: 'a,
        Self::Output: 'a;
}
impl Get<TextureFormat> for TextureAtlas {
    fn get<'a>(&'a self, format: TextureFormat) -> Option<&'a TextureAtlasOf>
    where
        Self::Output: 'a,
    {
        self.atlases.get(&format)
    }
}

impl std::fmt::Debug for TextureAtlas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextureAtlas").field("live", &self.live).field("atlases", &self.atlases).finish()
    }
}
