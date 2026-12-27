//! A texture font: its chars are drawn in an image, described by a data file ([`BitmapFontFile`], like a sprite sheet).
use crate::*;
use crate::texture::Texture;
use std::collections::{BTreeMap, HashMap};

/// A char of a texture font listed one by one in its file ([`BitmapFontFile::glyphs`]).
#[cfg_attr(feature = "serde", derive(Deserialize), serde(deny_unknown_fields))]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BitmapGlyph {
    pub char: char,
    /// The part of the image, in pixels (y goes up: `(0, 0)` is the bottom left pixel, like the rects of a sprite sheet).
    pub rect: Rect2i,
    /// From the top of its rect to the baseline, in pixels. `None`: the one of the font ([`BitmapFontFile::baseline`]).
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub baseline: Option<int>,
    /// How far the pen moves after it, in pixels. `None`: from its pixels (see [`BitmapFontFile::advance`]).
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub advance: Option<int>,
}

/// Chars of the same size, side by side in the image of a texture font: from left to right, then on the next line (below),
/// starting again at the x of the origin.
///
/// ```ron
/// (
///     // The size of a cell, in pixels.
///     size: (20, 20),
///     // The char of the first cell: the next ones follow (optional: `'\0'`). Here the ascii order, then latin-1.
///     first: '\0',
///     // Or the char of each cell, in order (optional).
///     // chars: "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
///     // Where the first cell is, from the top left of the image (optional: `(0, 0)`).
///     origin: (0, 0),
///     // The space between two cells, in both directions (optional: `0`, also named `margin`).
///     padding: 0,
///     // The columns and the rows (optional: as many as fit in the image).
///     layout: (16, 16),
///     // How many cells (optional: every cell of the layout).
///     count: 256,
/// )
/// ```
#[cfg_attr(feature = "serde", derive(Deserialize), serde(deny_unknown_fields))]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BitmapGrid {
    /// The size of a cell, in pixels.
    pub size: Vec2i,
    /// The char of the first cell, the next cells have the next chars. Without [`Self::chars`], a cell without any pixel is
    /// not a char (except the space).
    #[cfg_attr(feature = "serde", serde(default = "first_char"))]
    pub first: char,
    /// The char of each cell, in order: replaces [`Self::first`].
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub chars: Option<String>,
    /// The top left corner of the first cell, in pixels from the top left of the image (y goes down, unlike the rects of
    /// [`BitmapGlyph`]: the grid is read like a text).
    #[cfg_attr(feature = "serde", serde(default = "zero_pixels"))]
    pub origin: Vec2i,
    /// The space between two cells, in pixels, in both directions.
    #[cfg_attr(feature = "serde", serde(default, alias = "margin"))]
    pub padding: int,
    /// The columns (`x`) and the rows (`y`). `None`: as many as fit in the image.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub layout: Option<Vec2i>,
    /// How many cells. `None`: every cell.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub count: Option<int>,
}
#[cfg(feature = "serde")]
fn first_char() -> char {
    '\0'
}
#[cfg(feature = "serde")]
fn zero_pixels() -> Vec2i {
    Vec2i::ZERO
}

impl BitmapGrid {
    /// From the top left of the image, the ascii (then latin-1) order from `'\0'`, as many cells as fit.
    pub fn new(size: Vec2i) -> Self {
        Self { size, first: '\0', chars: None, origin: Vec2i::ZERO, padding: 0, layout: None, count: None }
    }

    /// The char and the rect of each cell in an image of this size, in order (y goes up, like the rects of [`BitmapGlyph`]).
    pub fn cells(&self, image: Vec2i) -> Result<Vec<(char, Rect2i)>, String> {
        let Self { size, origin, padding, .. } = *self;
        if size.x <= 0 || size.y <= 0 || origin.x < 0 || origin.y < 0 || padding < 0 {
            return Err("The size of a grid is positive, its origin and its padding are not negative".to_owned());
        }
        // How many cells fit after the origin: the last one needs no padding.
        let fitting = |length: int, origin: int, size: int| Ord::max(length - origin + padding, 0) / (size + padding);
        let (columns, rows) = match self.layout {
            Some(layout) => (layout.x, layout.y),
            None => (fitting(image.x, origin.x, size.x), fitting(image.y, origin.y, size.y)),
        };
        let cells = columns.saturating_mul(rows);
        let count = self.count.unwrap_or(cells);
        if columns <= 0 || rows <= 0 || count <= 0 || count > cells {
            return Err(format!("The grid has {cells} cells ({columns}x{rows}), not {count}"));
        }
        let written: Option<Vec<char>> = self.chars.as_ref().map(|chars| chars.chars().collect());
        let mut placed = Vec::new();
        for index in 0..count {
            let c = match &written {
                Some(written) => written.get(index as usize).copied(),
                None => char::from_u32(self.first as u32 + index as u32),
            };
            // No more written chars, or not a char (a surrogate).
            let Some(c) = c else { continue };
            let x = origin.x + (index % columns) * (size.x + padding);
            let top = origin.y + (index / columns) * (size.y + padding);
            if x + size.x > image.x || top + size.y > image.y {
                return Err(format!("The cell {index} of the grid is outside the image of {}x{} pixels", image.x, image.y));
            }
            placed.push((c, Rect2i::new(vec2i(x, image.y - top - size.y), size)));
        }
        Ok(placed)
    }
}

/// A texture font as written in its data file (`.ron`, `.json`...): an image, and where each char is in it. Its chars are
/// on a grid, listed one by one, or both (a listed char replaces the one of the grid):
///
/// ```ron
/// (
///     // The image, relative to the data file (optional: the image with the same name, like `pixel.png` for `pixel.ron`).
///     texture: "pixel.png",
///     // 16 x 16 cells of 20 x 20 pixels, in the ascii order (see `BitmapGrid`).
///     grid: (size: (20, 20)),
///     glyphs: [
///         // A part of the image: `((x, y), (width, height))`, in pixels from the bottom left.
///         (char: '€', rect: ((0, 0), (12, 20)), advance: 13),
///     ],
///     // Wider spaces, and one more pixel after `W` (optional).
///     advances: {' ': 8},
///     extra_advances: {'W': 1},
/// )
/// ```
///
/// The space is never drawn. Its pixels say what is not given:
///
/// - Its first pixel (from the top left) is the invisible color: a pixel of this color is never drawn, but counts in the
///   width of its char. So a char can have more space after it, and the space can have a width.
/// - Its lowest line of pixels is the baseline: the bottom row of the chars is the top row of that line.
///
/// The advance of a char is the column after its last pixel (invisible ones included), plus [`Self::spacing`].
#[cfg_attr(feature = "serde", derive(Deserialize), serde(deny_unknown_fields))]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BitmapFontFile {
    /// The image of the chars, relative to the data file, or a data URL. `None`: the image with the same name.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub texture: Option<String>,
    /// The chars on a grid of the image.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub grid: Option<BitmapGrid>,
    /// The chars one by one: they replace the ones of the grid.
    #[cfg_attr(feature = "serde", serde(default))]
    pub glyphs: Vec<BitmapGlyph>,
    /// From the top of a cell (or of the rect of a char) to the baseline, in pixels. `None`: from the pixels of the space,
    /// else the bottom of the cell.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub baseline: Option<int>,
    /// The height of a line, in pixels: a text of `size` maps it to `size`. `None`: the height of a cell (or of the
    /// tallest rect).
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub line_height: Option<int>,
    /// A pixel of this color is never drawn, but counts in the width of its char. `None`: the first pixel of the space.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub invisible: Option<ColorU8>,
    /// Added to the width of a char (from its left to its last pixel) to get its advance, in pixels.
    #[cfg_attr(feature = "serde", serde(default))]
    pub spacing: int,
    /// The advance of every char, in pixels (a monospace font). `None`: from the pixels of each one. A char without any
    /// pixel has the width of its rect.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub advance: Option<int>,
    /// The advance of some chars, in pixels, whatever their pixels.
    #[cfg_attr(feature = "serde", serde(default))]
    pub advances: BTreeMap<char, int>,
    /// Pixels added to the advance of some chars.
    #[cfg_attr(feature = "serde", serde(default))]
    pub extra_advances: BTreeMap<char, int>,
    /// Drawn for a char the font doesn't have. `None`: nothing.
    #[cfg_attr(feature = "serde", serde(default = "fallback_char", deserialize_with = "implicit_some"))]
    pub fallback: Option<char>,
}
#[cfg(feature = "serde")]
fn fallback_char() -> Option<char> {
    Some('?')
}

impl BitmapFontFile {
    /// The chars on `grid`, everything else from the pixels.
    pub fn new(grid: BitmapGrid) -> Self {
        Self {
            texture: None,
            grid: Some(grid),
            glyphs: Vec::new(),
            baseline: None,
            line_height: None,
            invisible: None,
            spacing: 0,
            advance: None,
            advances: BTreeMap::new(),
            extra_advances: BTreeMap::new(),
            fallback: Some('?'),
        }
    }
}

impl Load for BitmapFontFile {}
impl Save for BitmapFontFile {}

/// A char of a [`BitmapFont`], in pixels of its image.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BitmapChar {
    rect: Rect2i,
    /// The rows of its rect below the baseline.
    below: int,
    advance: int,
    /// It has pixels to draw.
    visible: bool,
}

/// A texture font, ready to be drawn: see [`BitmapFontFile`].
pub(crate) struct BitmapFont {
    file: BitmapFontFile,
    /// As it was read, to save it.
    image: Image,
    /// The pixels drawn: the invisible ones are transparent.
    drawn: Image,
    chars: HashMap<char, BitmapChar>,
    line_height: int,
    /// From the top of a line to the baseline.
    ascent: int,
}

impl BitmapFont {
    pub fn new(file: BitmapFontFile, image: Image) -> Result<Self, String> {
        let size = image.size();
        let mut rects: Vec<(char, Rect2i, Option<int>, Option<int>)> = Vec::new();
        let explicit_chars = file.grid.as_ref().is_some_and(|grid| grid.chars.is_some());
        if let Some(grid) = &file.grid {
            rects.extend(grid.cells(size)?.into_iter().map(|(c, rect)| (c, rect, None, None)));
        }
        for glyph in &file.glyphs {
            let (pos, end) = (glyph.rect.pos, glyph.rect.pos + glyph.rect.size);
            if pos.x < 0 || pos.y < 0 || end.x > size.x || end.y > size.y || glyph.rect.size.x <= 0 || glyph.rect.size.y <= 0 {
                return Err(format!("The rect {:?} of the char {:?} is not inside the image of {}x{} pixels", glyph.rect, glyph.char, size.x, size.y));
            }
            rects.retain(|(c, ..)| *c != glyph.char);
            rects.push((glyph.char, glyph.rect, glyph.baseline, glyph.advance));
        }
        if rects.is_empty() {
            return Err("A texture font has a `grid` or `glyphs`".to_owned());
        }

        // The pixels of `rect`, from its top row, then from its left.
        let source = &image;
        let pixels = |rect: Rect2i| (0..rect.size.y).rev().flat_map(move |y| (0..rect.size.x).map(move |x| (vec2i(x, y), source[rect.pos + vec2i(x, y)])));
        let space = rects.iter().find(|(c, ..)| *c == ' ').map(|(_, rect, ..)| *rect);
        let invisible = file.invisible.or_else(|| space.and_then(|rect| pixels(rect).find(|(_, pixel)| pixel.a > 0).map(|(_, pixel)| pixel)));
        let is_invisible = |pixel: ColorU8| pixel.a > 0 && Some(pixel) == invisible;

        let line_height = file.line_height.or(file.grid.as_ref().map(|grid| grid.size.y)).unwrap_or_else(|| rects.iter().map(|(_, rect, ..)| rect.size.y).max().unwrap_or(1));
        let line_height = Ord::max(line_height, 1);
        // The top row of the lowest line of invisible pixels of the space is the bottom row of the chars.
        let from_space = space.and_then(|rect| {
            let row = |y: int| (0..rect.size.x).any(|x| is_invisible(image[rect.pos + vec2i(x, y)]));
            let lowest = (0..rect.size.y).find(|y| row(*y))?;
            let top = (lowest..rect.size.y).take_while(|y| row(*y)).last()?;
            Some(rect.size.y - top)
        });
        let ascent = file.baseline.or(from_space).unwrap_or(line_height);

        let mut chars = HashMap::new();
        for (c, rect, baseline, advance) in rects {
            let counted = pixels(rect).filter(|(_, pixel)| pixel.a > 0);
            let width = counted.clone().map(|(p, _)| p.x + 1).max();
            let visible = c != ' ' && pixels(rect).any(|(_, pixel)| pixel.a > 0 && !is_invisible(pixel));
            // A cell of the grid without any pixel is not a char, unless the chars of the grid are written.
            if width.is_none() && c != ' ' && advance.is_none() && !explicit_chars && !file.glyphs.iter().any(|glyph| glyph.char == c) {
                continue;
            }
            let advance = advance
                .or(file.advances.get(&c).copied())
                .or(file.advance)
                .unwrap_or_else(|| width.map_or(rect.size.x, |width| width + file.spacing))
                + file.extra_advances.get(&c).copied().unwrap_or(0);
            let below = rect.size.y - baseline.unwrap_or(ascent);
            chars.insert(c, BitmapChar { rect, below, advance, visible });
        }

        let drawn = Image::from_fn(size, |p: Vec2i| {
            let pixel = image[p];
            if is_invisible(pixel) { ColorU8::rgba(0, 0, 0, 0) } else { pixel }
        });
        Ok(Self { file, image, drawn, chars, line_height, ascent })
    }

    pub fn file(&self) -> &BitmapFontFile {
        &self.file
    }
    pub fn image(&self) -> &Image {
        &self.image
    }
    /// The height of a line, in pixels: the font size of its glyphs.
    pub fn line_height(&self) -> FontSize {
        self.line_height as FontSize
    }

    /// `c` (a normal space for the ones of [`is_no_break_space`]), or the fallback char.
    fn get(&self, c: char) -> Option<&BitmapChar> {
        self.chars.get(&c).or_else(|| is_no_break_space(c).then(|| self.chars.get(&' ')).flatten()).or_else(|| self.chars.get(&self.file.fallback?))
    }
    /// In pixels of the image.
    fn pixel_metrics(&self, c: char) -> (GlyphMetrics, Option<&BitmapChar>) {
        match self.get(c) {
            Some(char) => {
                let bounds = if char.visible { Rect2::new(vec2(0., -char.below as float), char.rect.size.to_float()) } else { Rect2::new(Vec2::ZERO, Vec2::ZERO) };
                (GlyphMetrics { advance: char.advance as float, bounds }, Some(char))
            }
            None => (GlyphMetrics::default(), None),
        }
    }

    pub fn font_metrics(&self, size: float) -> FontMetrics {
        let scale = size / self.line_height as float;
        FontMetrics { ascent: self.ascent as float * scale, descent: (self.line_height - self.ascent) as float * scale, line_gap: 0. }
    }
    pub fn glyph_metrics(&self, c: char, size: float) -> GlyphMetrics {
        let scale = size / self.line_height as float;
        let (GlyphMetrics { advance, bounds }, _) = self.pixel_metrics(c);
        GlyphMetrics { advance: advance * scale, bounds: Rect2::new(bounds.pos * scale, bounds.size * scale) }
    }

    /// The glyph of `c` (or of the fallback char): a new texture of its pixels.
    pub fn glyph(&self, c: char) -> Glyph {
        let (metrics, char) = self.pixel_metrics(c);
        let image = match char {
            Some(char) if char.visible => GlyphImage::Texture(Texture::from(&self.drawn.subimage(char.rect))),
            _ => GlyphImage::None,
        };
        Glyph { char: c, font_size: self.line_height(), metrics, image }
    }
}

/// Reads an `Option`: in a format made to be read, its value can be written without `Some(...)`.
#[cfg(feature = "serde")]
fn implicit_some<'de, T: Deserialize<'de>, D: Deserializer<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    enum Written<T> {
        Value(T),
        Option(Option<T>),
    }
    if !deserializer.is_human_readable() {
        return Option::deserialize(deserializer);
    }
    Ok(match Written::deserialize(deserializer)? {
        Written::Value(value) => Some(value),
        Written::Option(value) => value,
    })
}

/// Writes the fields of a struct, in order. In a format made to be read, the ones that say nothing (their default) are left
/// out, and an `Option` is written as its value (read back by [`implicit_some`]). A binary format needs all of them.
#[cfg(feature = "serde")]
struct Fields<'a, S: Serializer> {
    fields: S::SerializeStruct,
    /// For each field: it says something, it isn't its default.
    says: &'a [bool],
    index: usize,
    all: bool,
}

#[cfg(feature = "serde")]
impl<'a, S: Serializer> Fields<'a, S> {
    fn new(serializer: S, name: &'static str, says: &'a [bool]) -> Result<Self, S::Error> {
        let all = !serializer.is_human_readable();
        let len = if all { says.len() } else { says.iter().filter(|says| **says).count() };
        Ok(Self { fields: serializer.serialize_struct(name, len)?, says, index: 0, all })
    }
    /// The next field.
    fn field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), S::Error> {
        use serde::ser::SerializeStruct;
        let written = self.all || self.says[self.index];
        self.index += 1;
        if written { self.fields.serialize_field(name, value) } else { self.fields.skip_field(name) }
    }
    /// The next field, an `Option`: its value, in a format made to be read.
    fn option<T: Serialize>(&mut self, name: &'static str, value: &Option<T>) -> Result<(), S::Error> {
        match value {
            Some(value) if !self.all => self.field(name, value),
            _ => self.field(name, value),
        }
    }
    fn end(self) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        self.fields.end()
    }
}

#[cfg(feature = "serde")]
impl Serialize for BitmapGlyph {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { char, rect, baseline, advance } = self;
        let says = [true, true, baseline.is_some(), advance.is_some()];
        let mut fields = Fields::new(serializer, "BitmapGlyph", &says)?;
        fields.field("char", char)?;
        fields.field("rect", rect)?;
        fields.option("baseline", baseline)?;
        fields.option("advance", advance)?;
        fields.end()
    }
}

/// `first: '\0'`, `origin: (0, 0)`, `padding: 0` and the missing options are left out of a format made to be read.
#[cfg(feature = "serde")]
impl Serialize for BitmapGrid {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { size, first, chars, origin, padding, layout, count } = self;
        let says = [true, *first != first_char(), chars.is_some(), *origin != zero_pixels(), *padding != 0, layout.is_some(), count.is_some()];
        let mut fields = Fields::new(serializer, "BitmapGrid", &says)?;
        fields.field("size", size)?;
        fields.field("first", first)?;
        fields.option("chars", chars)?;
        fields.field("origin", origin)?;
        fields.field("padding", padding)?;
        fields.option("layout", layout)?;
        fields.option("count", count)?;
        fields.end()
    }
}

/// What is the default (no `glyphs`, `spacing: 0`, `fallback: '?'`, the missing options...) is left out of a format made to
/// be read.
#[cfg(feature = "serde")]
impl Serialize for BitmapFontFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { texture, grid, glyphs, baseline, line_height, invisible, spacing, advance, advances, extra_advances, fallback } = self;
        let says = [
            texture.is_some(),
            grid.is_some(),
            !glyphs.is_empty(),
            baseline.is_some(),
            line_height.is_some(),
            invisible.is_some(),
            *spacing != 0,
            advance.is_some(),
            !advances.is_empty(),
            !extra_advances.is_empty(),
            *fallback != fallback_char(),
        ];
        let mut fields = Fields::new(serializer, "BitmapFontFile", &says)?;
        fields.option("texture", texture)?;
        fields.option("grid", grid)?;
        fields.field("glyphs", glyphs)?;
        fields.option("baseline", baseline)?;
        fields.option("line_height", line_height)?;
        fields.option("invisible", invisible)?;
        fields.field("spacing", spacing)?;
        fields.option("advance", advance)?;
        fields.field("advances", advances)?;
        fields.field("extra_advances", extra_advances)?;
        // `None` is written: left out, it would be `'?'`.
        fields.option("fallback", fallback)?;
        fields.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of 2 x 1 cells of 4 x 4 pixels: a space (its first pixel, pink, is the invisible color), then `A`.
    ///
    /// ```text
    /// space    A
    /// .... ##..
    /// .... ##..
    /// ppp. ##p.
    /// .... ....
    /// ```
    fn image() -> Image {
        let (pink, white) = (ColorU8::rgba(255, 0, 255, 255), ColorU8::rgba(255, 255, 255, 255));
        // y goes up: the row 3 is the top one.
        Image::from_fn(vec2i(8, 4), |p: Vec2i| match (p.x, p.y) {
            (0..=2, 1) => pink,
            (4..=5, 1..=3) => white,
            (6, 1) => pink,
            _ => ColorU8::rgba(0, 0, 0, 0),
        })
    }

    #[test]
    fn the_space_gives_the_invisible_color_the_baseline_and_its_width() {
        let font = BitmapFont::new(BitmapFontFile::new(BitmapGrid { chars: Some(" A".to_owned()), ..BitmapGrid::new(vec2i(4, 4)) }), image()).unwrap();
        // The top row of the line of the space (y = 1) is the bottom row of the chars: 3 rows above the baseline.
        assert_eq!(font.ascent, 3);
        assert_eq!(font.line_height(), 4);
        let space = font.chars[&' '];
        assert_eq!((space.advance, space.visible), (3, false));
        // `A` is 2 pixels wide, plus its invisible pixel and the transparent one between.
        let a = font.chars[&'A'];
        assert_eq!((a.advance, a.visible, a.below), (3, true, 1));
        // Its invisible pixel isn't drawn.
        assert_eq!(font.drawn[vec2i(6, 1)].a, 0);
        assert_eq!(font.drawn[vec2i(4, 3)].a, 255);
        // A char it doesn't have: `?` isn't there either.
        assert_eq!(font.glyph_metrics('Z', 4.), GlyphMetrics::default());
    }

    #[test]
    fn the_file_replaces_what_the_pixels_say() {
        let mut file = BitmapFontFile::new(BitmapGrid { chars: Some(" A".to_owned()), ..BitmapGrid::new(vec2i(4, 4)) });
        file.advances.insert(' ', 2);
        file.extra_advances.insert('A', 1);
        file.baseline = Some(4);
        file.fallback = Some('A');
        let font = BitmapFont::new(file, image()).unwrap();
        assert_eq!(font.chars[&' '].advance, 2);
        assert_eq!(font.chars[&'A'].advance, 4);
        assert_eq!(font.ascent, 4);
        // Scaled from pixels: a line of 8 for 4 pixels.
        assert_eq!(font.glyph_metrics('Z', 8.).advance, 8.);
        assert_eq!(font.font_metrics(8.), FontMetrics { ascent: 8., descent: 0., line_gap: 0. });
    }

    /// The texture font of the examples: `hexga_engine/asset/font/hexga_font.png`.
    #[cfg(feature = "serde")]
    #[test]
    fn the_texture_font_of_the_examples() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../hexga_engine/asset/font/hexga_font.ron");
        let file = BitmapFontFile::load_from_fs_at(path).unwrap();
        let image = Image::load_from_fs_at(path.replace(".ron", ".png")).unwrap();
        let font = BitmapFont::new(file, image).unwrap();
        assert_eq!((font.line_height(), font.ascent), (20, 15));
        // The control chars have no pixel.
        assert!(!font.chars.contains_key(&'\0') && !font.chars.contains_key(&'\u{9f}'));
        // The space: its pink line ends at the column 10. `!` has 2 pink columns after it.
        let advance = |c: char| font.chars[&c].advance;
        assert_eq!((advance(' '), advance('!'), advance('A')), (11, 7, 10));
        assert!(!font.chars[&' '].visible && font.chars[&'A'].visible);
        assert_eq!(font.glyph_metrics('\u{a0}', 8.), font.glyph_metrics(' ', 8.));
        // The rows of `g` below the baseline (its cell goes 5 rows below).
        assert_eq!(font.chars[&'g'].below, 5);
        assert!(font.chars.contains_key(&'é'));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_grid_is_read_from_ron() {
        let file = BitmapFontFile::load_from_bytes_with_extension(b"(grid: (size: (20, 20), layout: (16, 16)), extra_advances: {'W': 1})", Some("ron")).unwrap();
        let grid = file.grid.clone().unwrap();
        assert_eq!((grid.size, grid.layout, grid.first), (vec2i(20, 20), Some(vec2i(16, 16)), '\0'));
        assert_eq!(file.fallback, Some('?'));
        assert_eq!(file.extra_advances[&'W'], 1);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn only_what_isnt_the_default_is_written_to_be_read() {
        let mut file = BitmapFontFile::new(BitmapGrid { layout: Some(vec2i(16, 16)), ..BitmapGrid::new(vec2i(20, 20)) });
        file.texture = Some("font.png".to_owned());
        let ron = String::from_utf8(file.save_to_bytes_with_extension(Some("ron")).unwrap().0).unwrap();
        // The first char ('\0'), the origin, the padding... are the defaults.
        assert!(!["first", "origin", "padding", "count", "glyphs", "spacing", "advances", "fallback", "Some"].iter().any(|field| str::contains(&ron, field)), "{ron}");
        assert!(str::contains(&ron, "\"font.png\"") && str::contains(&ron, "layout"), "{ron}");
        assert_eq!(BitmapFontFile::load_from_bytes_with_extension(ron.as_bytes(), Some("ron")).unwrap(), file);

        // Not the defaults: written, `None` too for the fallback (left out, it would be `'?'`).
        file.grid = Some(BitmapGrid { first: ' ', padding: 1, ..BitmapGrid::new(vec2i(8, 8)) });
        file.glyphs.push(BitmapGlyph { char: '€', rect: Rect2i::new(vec2i(0, 0), vec2i(8, 8)), baseline: None, advance: Some(9) });
        file.fallback = None;
        for extension in ["ron", "json"] {
            let written = file.save_to_bytes_with_extension(Some(extension)).unwrap().0;
            let text = String::from_utf8(written.clone()).unwrap();
            let has = |field: &str| str::contains(&text, field);
            assert!(has("first") && has("padding") && has("fallback") && !has("baseline"), "{text}");
            assert_eq!(BitmapFontFile::load_from_bytes_with_extension(&written, Some(extension)).unwrap(), file);
        }
    }

    /// A binary format has every field, in order.
    #[cfg(feature = "serde")]
    #[test]
    fn every_field_is_written_in_binary() {
        let mut file = BitmapFontFile::new(BitmapGrid::new(vec2i(20, 20)));
        assert_eq!(BitmapFontFile::from_tmp_bin_bytes(&file.to_tmp_bin().unwrap()).unwrap(), file);
        file.glyphs.push(BitmapGlyph { char: 'A', rect: Rect2i::new(vec2i(0, 0), vec2i(8, 8)), baseline: Some(6), advance: None });
        file.extra_advances.insert('W', 1);
        file.fallback = None;
        assert_eq!(BitmapFontFile::from_tmp_bin_bytes(&file.to_tmp_bin().unwrap()).unwrap(), file);
    }
}
