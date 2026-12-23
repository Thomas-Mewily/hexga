//! A view of the textures on the gpu, and how the [`TexturePacker`] packs them: to debug it.
use super::*;
use std::fmt::Write as _;

/// The page of [`TexturePackerSnapshot::to_html`]: `/*TEXTURE_PACKER_DATA*/` is replaced by [`TexturePackerSnapshot::to_json`].
const TEXTURE_PACKER_HTML: &str = include_str!("texture_packer.html");

/// Identifies a [`TexturePage`]: never given to another one while the app runs.
pub type TexturePageID = u64;

/// A gpu texture known by the [`TexturePacker`]: a page of an atlas, shared by textures, or the own gpu texture of a
/// [`Texture`] that is not in the atlas (too big, or made from a [`GpuTexture`]). See [`TexturePackerExt::snapshot`].
#[derive(Clone, Debug)]
pub struct TexturePage {
    pub id: TexturePageID,
    pub format: TextureFormat,
    /// A page of an atlas: else, the own gpu texture of a texture.
    pub atlased: bool,
    /// The places of the textures in it, their margin included (see [`Texture`]), sorted from the top left, like they are packed. Like the
    /// position of an image, y goes up. The whole gpu texture when it is not [`Self::atlased`].
    pub textures: Vec<Rect2i>,
    pub raw: GpuTexture,
}

impl TexturePage {
    /// The part of the page that has textures, from `0` to `1`.
    pub fn used_coef(&self) -> float {
        let area = Ord::max(self.size().area(), 1);
        self.textures.iter().map(|rect| rect.size.area()).sum::<int>() as float / area as float
    }

    /// The bytes it takes on the gpu.
    pub fn gpu_bytes(&self) -> u64 {
        self.raw.gpu_bytes()
    }

    /// The whole page, to draw it (ex: in a debug menu). It doesn't add a page to the [`TexturePacker`].
    pub fn texture(&self) -> Texture {
        Texture::whole_gpu_texture(&self.raw)
    }

    /// Its pixels, read back from the gpu (it waits for the gpu, so never in a browser): only for the 8 bits formats (see
    /// [`Image::try_from`]).
    pub fn to_image(&self) -> EncodeResult<Image> {
        Image::try_from(&self.raw)
    }

    /// Its pixels, read back from the gpu without waiting: `done` gets them later (see [`GpuTexture::read_back_then`]). Works in a
    /// browser.
    pub fn read_back_then(&self, done: impl FnOnce(EncodeResult<Image>) + wgpu::WasmNotSend + 'static) {
        self.raw.read_back_then(done);
    }
}

/// Size in pixels.
impl GetSize<int, 2> for TexturePage {
    fn size(&self) -> Vec2i {
        self.raw.size()
    }
}

/// The gpu textures of the [`TexturePacker`] at a moment (see [`TexturePackerExt::snapshot`]), by id.
#[derive(Clone, Debug, Default)]
pub struct TexturePackerSnapshot {
    pub pages: Vec<TexturePage>,
}

impl TexturePackerSnapshot {
    /// The page `id`, if it exists.
    pub fn page(&self, id: TexturePageID) -> Option<&TexturePage> {
        self.pages.iter().find(|page| page.id == id)
    }

    /// Only the page `id`: no page if it doesn't exist.
    pub fn only(mut self, id: TexturePageID) -> Self {
        self.pages.retain(|page| page.id == id);
        self
    }

    /// As JSON: `{"pages":[{"id":1,"format":"rgba_u8_srgb","size":[4096,4096],"atlased":true,"bytes":67108864,
    /// "textures":[[x,y,w,h]],"image":null}]}`. `image` is the url of the pixels of a page, given by `image` (ex: the file
    /// where they are), or `null`. Safe inside a `<script>`.
    pub fn to_json(&self, mut image: impl FnMut(&TexturePage) -> Option<String>) -> String {
        let mut json = String::from("{\"pages\":[");
        for (index, page) in self.pages.iter().enumerate() {
            if index != 0 {
                json.push(',');
            }
            let size = page.size();
            let _ = write!(json, "{{\"id\":{},\"format\":\"{}\",\"size\":[{},{}],\"atlased\":{},\"bytes\":{},\"textures\":[", page.id, format_name(page.format), size.x, size.y, page.atlased, page.gpu_bytes());
            for (index, rect) in page.textures.iter().enumerate() {
                if index != 0 {
                    json.push(',');
                }
                let _ = write!(json, "[{},{},{},{}]", rect.pos.x, rect.pos.y, rect.size.x, rect.size.y);
            }
            json.push_str("],\"image\":");
            match image(page) {
                Some(url) => json_string(&mut json, &url),
                None => json.push_str("null"),
            }
            json.push('}');
        }
        json.push_str("]}");
        json
    }

    /// A page showing each gpu texture, its pixels and the places of its textures, to open in a browser. `image` gives the
    /// url of the pixels of a page (see [`Self::to_json`]): a page without one shows the places only.
    ///
    /// The page can show another snapshot without being reloaded: its `hexga_textures_update(json)` takes a [`Self::to_json`].
    /// When `window.hexga_texture_page_rgba(id)` is set (to a function returning the rgba bytes of a page, its top row
    /// first, or `null`), it reads the pixels of the pages that have no url (a live view of an app, like on the website).
    pub fn to_html(&self, image: impl FnMut(&TexturePage) -> Option<String>) -> String {
        TEXTURE_PACKER_HTML.replace("/*TEXTURE_PACKER_DATA*/", &self.to_json(image))
    }
}

/// Like its serialization.
fn format_name(format: TextureFormat) -> &'static str {
    match format {
        TextureFormat::RgbaU8Srgb => "rgba_u8_srgb",
        TextureFormat::RgbaU8 => "rgba_u8",
        TextureFormat::BgraU8Srgb => "bgra_u8_srgb",
        TextureFormat::BgraU8 => "bgra_u8",
        TextureFormat::RgbaU16 => "rgba_u16",
        TextureFormat::RgbaF16 => "rgba_f16",
        TextureFormat::RgbaF32 => "rgba_f32",
    }
}

/// A JSON string, also safe inside a `<script>` (no `<`).
fn json_string(output: &mut String, text: &str) {
    output.push('"');
    for c in text.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '<' => output.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
}
