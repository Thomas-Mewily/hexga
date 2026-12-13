//! The format of the data file of a [`SpriteSheet`]: [`SpriteSheetFile`], [`SpriteFrames`], [`SpriteFrame`],
//! [`SpriteGrid`] and [`FrameDuration`].
//!
//! They are serialized for two kinds of formats. In the ones made to be read (ron, json...), what is not needed is left
//! out, and a value is what it looks like (a duration is a number, or a pair). In the binary ones (postcard...), which
//! can't guess what comes next, everything is written, with the variant of each enum.
use super::*;

/// How long a frame is shown. Written as seconds (`0.1`), or as a number of frames at a given fps (`(2, 60)`: 2 frames at
/// 60 fps).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FrameDuration {
    Secs(float),
    /// Fraction `(frames, fps)`
    Fract(float, float),
}

/// [`FrameDuration`] in a binary format.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(remote = "FrameDuration", rename_all = "snake_case")]
enum TaggedDuration {
    Secs(float),
    Fract(float, float),
}
/// [`FrameDuration`] in a format made to be read.
#[cfg(feature = "serde")]
#[derive(Serialize, Deserialize)]
#[serde(remote = "FrameDuration", untagged, rename_all = "snake_case")]
enum WrittenDuration {
    Secs(float),
    Fract(float, float),
}
#[cfg(feature = "serde")]
impl Serialize for FrameDuration {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match serializer.is_human_readable() {
            true => WrittenDuration::serialize(self, serializer),
            false => TaggedDuration::serialize(self, serializer),
        }
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for FrameDuration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match deserializer.is_human_readable() {
            true => WrittenDuration::deserialize(deserializer),
            false => TaggedDuration::deserialize(deserializer),
        }
    }
}

impl From<FrameDuration> for Duration {
    /// Zero when the fps isn't positive.
    fn from(duration: FrameDuration) -> Self {
        match duration {
            FrameDuration::Secs(seconds) => Duration::from_secs(seconds),
            FrameDuration::Fract(frames, fps) => Duration::from_secs(if fps > 0. { frames / fps } else { 0. }),
        }
    }
}
/// In seconds.
impl From<float> for FrameDuration {
    fn from(seconds: float) -> Self {
        Self::Secs(seconds)
    }
}
impl From<Duration> for FrameDuration {
    fn from(duration: Duration) -> Self {
        Self::Secs(duration.secs())
    }
}

/// A frame of a sprite sheet file ([`SpriteSheetFile`]).
#[cfg_attr(feature = "serde", derive(Deserialize), serde(deny_unknown_fields))]
#[derive(Clone, PartialEq, Debug)]
pub struct SpriteFrame {
    /// Its texture: an image file, relative to the data file. `None`: the texture of the sprite sheet.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub texture: Option<String>,
    /// The part of the texture, in pixels (y goes up: `(0, 0)` is the bottom left pixel). `None`: the whole texture.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub rect: Option<Rect2i>,
    pub duration: FrameDuration,
}

#[cfg(feature = "serde")]
impl Serialize for SpriteFrame {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { texture, rect, duration } = self;
        let all = !serializer.is_human_readable();
        let len = 1 + usize::from(all || texture.is_some()) + usize::from(all || rect.is_some());
        let mut frame = serializer.serialize_struct("SpriteFrame", len)?;
        serialize_optional(&mut frame, "texture", texture, all)?;
        serialize_optional(&mut frame, "rect", rect, all)?;
        frame.serialize_field("duration", duration)?;
        frame.end()
    }
}

/// Frames of the same size, side by side in the texture of the sprite sheet: from left to right, then on the next line
/// (below), starting again at the x of the origin.
///
/// ```ron
/// (
///     // The size of a frame, in pixels.
///     size: (24, 24),
///     // The duration of each one: here 8 frames at 60 fps.
///     duration: (8, 60),
///     // How many frames (optional: every cell of the layout).
///     count: 7,
///     // Where the first frame is, from the top left of the texture (optional: `(0, 0)`).
///     origin: (1, 1),
///     // The space between two frames, in both directions (optional: `0`, also named `margin`).
///     padding: 2,
///     // The columns and the rows (optional: as many as fit in the texture).
///     layout: (4, 2),
/// )
/// ```
#[cfg_attr(feature = "serde", derive(Deserialize), serde(deny_unknown_fields))]
#[derive(Clone, PartialEq, Debug)]
pub struct SpriteGrid {
    /// The size of a frame, in pixels.
    pub size: Vec2i,
    /// The duration of each frame.
    pub duration: FrameDuration, // Todo: impossibe to control the duration PER frame.
    /// How many frames. `None`: every cell.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub count: Option<int>,
    /// The top left corner of the first frame, in pixels from the top left of the texture (y goes down, unlike the rects
    /// of [`SpriteFrame`]: the grid is read like a text).
    #[cfg_attr(feature = "serde", serde(default = "zero_pixels"))]
    pub origin: Vec2i,
    /// The space between two frames, in pixels, in both directions.
    #[cfg_attr(feature = "serde", serde(default, alias = "margin"))]
    pub padding: int,
    /// The columns (`x`) and the rows (`y`). `None`: as many as fit in the texture.
    #[cfg_attr(feature = "serde", serde(default, deserialize_with = "implicit_some"))]
    pub layout: Option<Vec2i>,
}
#[cfg(feature = "serde")]
fn zero_pixels() -> Vec2i {
    Vec2i::ZERO
}

#[cfg(feature = "serde")]
impl Serialize for SpriteGrid {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { size, duration, count, origin, padding, layout } = self;
        let all = !serializer.is_human_readable();
        let (has_origin, has_padding) = (all || *origin != Vec2i::ZERO, all || *padding != 0);
        let optional = usize::from(all || count.is_some()) + usize::from(all || layout.is_some());
        let len = 2 + optional + usize::from(has_origin) + usize::from(has_padding);
        let mut grid = serializer.serialize_struct("SpriteGrid", len)?;
        grid.serialize_field("size", size)?;
        grid.serialize_field("duration", duration)?;
        serialize_optional(&mut grid, "count", count, all)?;
        match has_origin {
            true => grid.serialize_field("origin", origin)?,
            false => grid.skip_field("origin")?,
        }
        match has_padding {
            true => grid.serialize_field("padding", padding)?,
            false => grid.skip_field("padding")?,
        }
        serialize_optional(&mut grid, "layout", layout, all)?;
        grid.end()
    }
}

impl SpriteGrid {
    /// From the top left of the texture, without padding, as many frames as fit.
    pub fn new(size: Vec2i, duration: impl Into<FrameDuration>) -> Self {
        Self { size, duration: duration.into(), count: None, origin: Vec2i::ZERO, padding: 0, layout: None }
    }

    /// The rects of the frames in a texture of this size, in order (y goes up, like the rects of [`SpriteFrame`]).
    pub fn rects(&self, texture: Vec2i) -> Result<Vec<Rect2i>, String> {
        let Self { size, origin, padding, .. } = *self;
        if size.x <= 0 || size.y <= 0 || origin.x < 0 || origin.y < 0 || padding < 0 {
            return Err("The size of a grid is positive, its origin and its padding are not negative".to_owned());
        }
        // How many cells fit after the origin: the last one needs no padding.
        let fitting = |length: int, origin: int, size: int| Ord::max(length - origin + padding, 0) / (size + padding);
        let (columns, rows) = match self.layout {
            Some(layout) => (layout.x, layout.y),
            None => (fitting(texture.x, origin.x, size.x), fitting(texture.y, origin.y, size.y)),
        };
        if columns <= 0 || rows <= 0 {
            return Err(format!("No frame of the grid fits in the texture of {}x{} pixels", texture.x, texture.y));
        }
        let cells = columns.saturating_mul(rows);
        let count = self.count.unwrap_or(cells);
        if count <= 0 || count > cells {
            return Err(format!("The grid has {cells} cells ({columns}x{rows}), not {count}"));
        }
        let mut rects = Vec::new();
        for index in 0..count {
            let x = origin.x + (index % columns) * (size.x + padding);
            let top = origin.y + (index / columns) * (size.y + padding);
            if x + size.x > texture.x || top + size.y > texture.y {
                return Err(format!("The frame {index} of the grid is outside the texture of {}x{} pixels", texture.x, texture.y));
            }
            rects.push(Rect2i::new(vec2i(x, texture.y - top - size.y), size));
        }
        Ok(rects)
    }
}

/// The frames of a sprite sheet file ([`SpriteSheetFile`]).
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
#[derive(Clone, PartialEq, Debug)]
pub enum SpriteFrames {
    /// One by one. Written `frames: [...]` in a file.
    List(Vec<SpriteFrame>),
    /// On a grid of the texture of the sprite sheet. Written `grid: (...)` in a file.
    Grid(SpriteGrid),
}
impl From<Vec<SpriteFrame>> for SpriteFrames {
    fn from(frames: Vec<SpriteFrame>) -> Self {
        Self::List(frames)
    }
}
impl From<SpriteGrid> for SpriteFrames {
    fn from(grid: SpriteGrid) -> Self {
        Self::Grid(grid)
    }
}

/// A sprite sheet as written in its data file (`.ron`, `.json`...). Its frames are either listed one by one:
///
/// ```ron
/// (
///     // The texture of the frames without one, relative to the data file (optional: the image with the same name, like
///     // `walk.png` for `walk.ron`).
///     texture: "characters.png",
///     frames: [
///         // A part of the texture of the sprite sheet: `((x, y), (width, height))`, in pixels from the bottom left
///         (rect: ((0, 0), (16, 16)), duration: 0.1),
///         (rect: ((16, 0), (16, 16)), duration: (6, 60)),
///         // A whole other texture (or a part of it, with `rect`)
///         (texture: "walk_end.png", duration: 0.2),
///     ],
///     // Optional: `true` by default.
///     repeat: false,
///     // Optional: `false` by default.
///     ping_pong: true,
/// )
/// ```
///
/// Or placed on a grid (see [`SpriteGrid`]):
///
/// ```ron
/// (grid: (size: (16, 16), duration: 0.1))
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct SpriteSheetFile {
    /// The texture of the frames without one, relative to the data file. `None`: the image with the same name.
    pub texture: Option<String>,
    pub frames: SpriteFrames,
    pub repeat: bool,
    /// Plays the frames in order, then in reverse. `false` by default.
    pub ping_pong: bool,
}

#[cfg(feature = "serde")]
impl Serialize for SpriteSheetFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self { texture, frames, repeat, ping_pong } = self;

        // In the order of `BinaryFile`.
        if !serializer.is_human_readable() {
            let mut file = serializer.serialize_struct("SpriteSheetFile", 4)?;
            file.serialize_field("texture", texture)?;
            file.serialize_field("frames", frames)?;
            file.serialize_field("repeat", repeat)?;
            file.serialize_field("ping_pong", ping_pong)?;
            return file.end();
        }

        let len = 1 + usize::from(texture.is_some()) + usize::from(!repeat) + usize::from(*ping_pong);
        let mut file = serializer.serialize_struct("SpriteSheetFile", len)?;
        serialize_optional(&mut file, "texture", texture, false)?;
        match frames {
            SpriteFrames::List(list) => file.serialize_field("frames", list)?,
            SpriteFrames::Grid(grid) => file.serialize_field("grid", grid)?,
        }
        match repeat {
            false => file.serialize_field("repeat", repeat)?,
            true => file.skip_field("repeat")?,
        }
        match ping_pong {
            true => file.serialize_field("ping_pong", ping_pong)?,
            false => file.skip_field("ping_pong")?,
        }
        file.end()
    }
}

/// [`SpriteSheetFile`] as read from a binary format.
#[cfg(feature = "serde")]
#[derive(Deserialize)]
#[serde(rename = "SpriteSheetFile")]
struct BinaryFile {
    texture: Option<String>,
    frames: SpriteFrames,
    repeat: bool,
    ping_pong: bool,
}
/// [`SpriteSheetFile`] as read from a format made to be read: `frames` or `grid`.
#[cfg(feature = "serde")]
#[derive(Deserialize)]
#[serde(rename = "SpriteSheetFile", deny_unknown_fields)]
struct WrittenFile {
    #[serde(default, deserialize_with = "implicit_some")]
    texture: Option<String>,
    #[serde(default)]
    frames: Vec<SpriteFrame>,
    #[serde(default, deserialize_with = "implicit_some")]
    grid: Option<SpriteGrid>,
    #[serde(default = "repeat_default")]
    repeat: bool,
    #[serde(default)]
    ping_pong: bool,
}
#[cfg(feature = "serde")]
fn repeat_default() -> bool {
    true
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for SpriteSheetFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            let BinaryFile { texture, frames, repeat, ping_pong } = BinaryFile::deserialize(deserializer)?;
            return Ok(Self { texture, frames, repeat, ping_pong });
        }
        let WrittenFile { texture, frames, grid, repeat, ping_pong } = WrittenFile::deserialize(deserializer)?;
        let frames = match grid {
            Some(_) if !frames.is_empty() => return Err(serde::de::Error::custom("A sprite sheet has `frames` or a `grid`, not both")),
            Some(grid) => SpriteFrames::Grid(grid),
            None => SpriteFrames::List(frames),
        };
        Ok(Self { texture, frames, repeat, ping_pong })
    }
}

impl Load for SpriteSheetFile {}
impl Save for SpriteSheetFile {}

/// A field that is an `Option`: with `all` (a binary format), written as it is. Else written without `Some(...)`, and
/// left out when it is `None`.
#[cfg(feature = "serde")]
fn serialize_optional<S, T>(fields: &mut S, name: &'static str, value: &Option<T>, all: bool) -> Result<(), S::Error>
where
    S: serde::ser::SerializeStruct,
    T: Serialize,
{
    match value {
        _ if all => fields.serialize_field(name, value),
        Some(value) => fields.serialize_field(name, value),
        None => fields.skip_field(name),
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
