//! A pipe made of parts with variations, and of things placed on it: a valve, a window... See the example `pipe` for the simplest one.
//!
//! - Its sprites are in `asset/pipe_complex.ron`: an array of variations for each part, and the overlays by name. Each one is a part of
//!   `asset/pipe_complex.png`, or a file loaded as a [`TextureAnimation`]: here `asset/pipe_coin.gif`, but an Aseprite file or a sprite sheet
//!   works too. A new one is a line more in the `.ron`, nothing to change here.
//! - Each part is bent along the path with [`DrawAlong`], each overlay is turned with it but not bent.
//! - "Variation": click a part to change it to its next variation (the right button: the previous one).
//! - An overlay: click the pipe to place it. Drag the ones already there to move them, click them with the right button to remove them.
//!   "Centered": in the middle of the part, else where the mouse is.
//! - Drag the white points to change the path.
//!
//! Run with `cargo run -p hexga_trajectory --example pipe_complex`
use hexga_engine::prelude::*;
use hexga_engine::random::RngDummy64;
use std::{collections::BTreeMap, path::Path};

/// What is shown: from -1 to 1 on `y`, as wide as a 16:9 window on `x`.
const WORLD: Rect2 = rect2(-16. / 9., -1., 32. / 9., 2.);
/// The ui, on the right.
const PANEL: Rect2 = rect2(16. / 9. - 0.75, -0.97, 0.72, 1.94);
/// The height of the pipe: each part is as long as high (its pixels are square).
const THICKNESS: float = 0.24;
/// The pixels of a part along the pipe, and across it.
const PIXELS: float = 32.;
/// How close to a point of the path a click is on it.
const REACH: float = 0.05;

/// `pipe_complex.ron`: the variations of each part, and the overlays.
#[derive(Serialize, Deserialize)]
struct PipeFile {
    /// The image, next to this file.
    texture: String,
    top: Vec<SpriteSource>,
    middle: Vec<SpriteSource>,
    bottom: Vec<SpriteSource>,
    overlays: BTreeMap<String, SpriteSource>,
}
impl Load for PipeFile {}

#[derive(Serialize, Deserialize)]
#[serde(untagged, rename_all = "snake_case")]
enum SpriteSource {
    /// A part of [`PipeFile::texture`], in pixels.
    Rect(Rect2i),
    /// A gif, an Aseprite file, an image, a sprite sheet... next to this file.
    File(String),
}

/// A still sprite is an animation of one frame.
type Sprite = Animation<TextureAnimation>;

/// The sprites of the pipe: the ones of a [`PipeFile`], loaded.
struct Sprites {
    tops: Vec<Sprite>,
    middles: Vec<Sprite>,
    bottoms: Vec<Sprite>,
    overlays: Vec<(String, Sprite)>,
}
impl Sprites {
    fn load(path: &Path) -> FileResult<Self> {
        let PipeFile { texture, top, middle, bottom, overlays } = PipeFile::load(path)?;
        let texture = Texture::load(path.with_file_name(texture))?;
        let sprite = |source: SpriteSource| -> FileResult<Sprite> {
            Ok(Animation::new(match source {
                SpriteSource::Rect(rect) => TextureAnimation::Texture(TextureRegion::new(texture.clone_handle(), rect.to_float())),
                SpriteSource::File(file) => TextureAnimation::load(path.with_file_name(file))?,
            }))
        };
        let sprites = |sources: Vec<SpriteSource>| sources.into_iter().map(sprite).collect::<FileResult<Vec<_>>>();
        Ok(Self {
            tops: sprites(top)?,
            middles: sprites(middle)?,
            bottoms: sprites(bottom)?,
            overlays: overlays.into_iter().map(|(name, source)| Ok((name, sprite(source)?))).collect::<FileResult<_>>()?,
        })
    }
    fn update(&mut self, dt: Duration) {
        let parts = [&mut self.tops, &mut self.middles, &mut self.bottoms].into_iter().flatten();
        for sprite in parts.chain(self.overlays.iter_mut().map(|(_, sprite)| sprite)) {
            sprite.update(dt);
        }
    }
}

/// With its texture going down along the trajectory, like the sprites of the pipe, not from its left to its right.
struct Down<P>(DrawAlong<P>);
impl<P: ITrajectory<float, 2>> DrawShape for Down<P> {
    fn draw_textured_in<D: Drawer>(&self, textures: &DrawTextures<D::Texture>, drawer: &mut D) {
        let color = drawer.mixed_color();
        let vertices: Vec<Vertex> = self.0.triangles_in(drawer).flatten().map(|point| {
            let uv = UV::new(point.coef.y as _, point.coef.x as _);
            Vertex { uv: std::array::from_fn(|t| textures[t].uv_of(uv)), ..point.vertex(color) }
        }).collect();
        let indices: Vec<VertexIndex> = (0..vertices.len() as VertexIndex).collect();
        drawer.geometry_indexed_with_textures(textures.each_ref().map(DrawTexture::texture), &vertices, &indices);
    }
}

/// Something placed on a part.
#[derive(Clone, Copy)]
struct Overlay {
    /// Its index in [`Sprites::overlays`].
    kind: usize,
    /// From the middle of its part, for a part of a size of one: `x` along the pipe, `y` across it. Mostly zero.
    pos: Vec2,
}

#[derive(Clone, Default)]
struct Part {
    variation: usize,
    overlays: Vec<Overlay>,
}

struct Pipe {
    path: Trajectory,
    top: Part,
    /// As many as there were at most: the ones a shorter path doesn't show come back with a longer one.
    middles: Vec<Part>,
    bottom: Part,
}
impl Pipe {
    /// How many middles there are, and the length of each one: as many as fit, a bit stretched to join the ends.
    fn middles(&self) -> (usize, float) {
        let between = self.path.lap_length() - THICKNESS * 2.;
        let count = Ord::max((between / THICKNESS).round() as usize, 1);
        (count, float::max(between, 0.01) / count as float)
    }
    /// The number of parts: the top, the middles, the bottom.
    fn count(&self) -> usize {
        self.middles().0 + 2
    }
    fn part_mut(&mut self, index: usize) -> &mut Part {
        match index {
            0 => &mut self.top,
            _ if index + 1 == self.count() => &mut self.bottom,
            _ => &mut self.middles[index - 1],
        }
    }
    fn part(&self, index: usize) -> &Part {
        match index {
            0 => &self.top,
            _ if index + 1 == self.count() => &self.bottom,
            _ => &self.middles[index - 1],
        }
    }
    /// Where the middle of a part is along the path, and its length.
    fn place(&self, index: usize) -> (float, float) {
        let (count, each) = self.middles();
        match index {
            0 => (THICKNESS / 2., THICKNESS),
            _ if index > count => (self.path.lap_length() - THICKNESS / 2., THICKNESS),
            _ => (THICKNESS + each * (index as float - 0.5), each),
        }
    }
    /// The part at `pos`, and where it is in it (see [`Overlay::pos`]).
    fn at(&self, pos: Vec2) -> Option<(usize, Vec2)> {
        let nearest = self.path.nearest(pos);
        if nearest.distance_to > THICKNESS / 2. {
            return None;
        }
        let (count, each) = self.middles();
        let distance = nearest.sample.distance;
        let index = if distance < THICKNESS { 0 } else { Ord::min(((distance - THICKNESS) / each) as usize, count) + 1 };
        let (middle, length) = self.place(index);
        Some((index, vec2((distance - middle) / length, (pos - nearest.sample.pos).dot(nearest.sample.normal()) / THICKNESS)))
    }
    /// An overlay whose center is close to `pos`: its part, and its index in it. The last one placed first.
    fn overlay_at(&self, pos: Vec2) -> Option<(usize, usize)> {
        let is_there = |part: usize, overlay: &Overlay| (self.overlay_pos(part, overlay) - pos).length() < THICKNESS * 0.35;
        (0..self.count()).find_map(|part| Some((part, self.part(part).overlays.iter().rposition(|overlay| is_there(part, overlay))?)))
    }
    fn overlay_pos(&self, part: usize, overlay: &Overlay) -> Vec2 {
        let (middle, length) = self.place(part);
        let sample = self.path.sample(middle + overlay.pos.x * length);
        sample.pos + sample.normal() * overlay.pos.y * THICKNESS
    }
    fn draw_part(&self, index: usize) -> DrawAlong<&Trajectory> {
        let (middle, length) = self.place(index);
        DrawAlong::new(&self.path, middle, vec2(length, THICKNESS))
    }
    fn draw_overlay(&self, part: usize, overlay: &Overlay, sprites: &Sprites) {
        let Some(texture) = sprites.overlays[overlay.kind].1.value() else { return };
        let size = texture.texture_size().to_float() / PIXELS * THICKNESS;
        // Not bent: on a straight line, along the path there.
        let (middle, length) = self.place(part);
        let half = self.path.sample(middle + overlay.pos.x * length).tangent * size.y / 2.;
        let pos = self.overlay_pos(part, overlay);
        Down(DrawAlong::whole(Segment::new(pos - half, pos + half), size.x)).with_texture(texture).with(Sampler::NEAREST).draw();
    }
}

/// Mostly plain, with nothing on it.
fn random_part(rng: &mut RngDummy64, variations: usize, overlays: usize) -> Part {
    let mut chance = |part: float| rng.random_inside::<float, _>(&(0. ..1.)) < part;
    let (varied, covered) = (chance(0.35), overlays > 0 && chance(0.3));
    let mut pick = |count: usize| Ord::min(rng.random_inside(&(0. ..count as float)) as usize, count - 1);
    Part {
        variation: if varied { pick(variations) } else { 0 },
        overlays: if covered { vec![Overlay { kind: pick(overlays), pos: Vec2::ZERO }] } else { Vec::new() },
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Variation,
    Overlay(usize),
}

enum Dragged {
    Point(usize),
    /// Its part, and its index in it.
    Overlay(usize, usize),
}

#[hexga_engine::main]
async fn main() {
    wasm_embbed_dir!("../../experimental/hexga_engine/asset", "experimental/hexga_engine/asset");
    let mut sprites = Sprites::load(Path::new("experimental/hexga_engine/asset/pipe_complex.ron")).expect("failed to read the sprites of the pipe");
    let tools: Vec<(Tool, String)> = std::iter::once((Tool::Variation, "Variation".to_owned())).chain(sprites.overlays.iter().enumerate().map(|(i, (name, _))| (Tool::Overlay(i), name.clone()))).collect();

    let path = Trajectory::from_points([vec2(-1.5, 0.7), vec2(-0.2, 0.65), vec2(-0.05, 0.1), vec2(-1.1, 0.), vec2(-1.25, -0.6), vec2(0.7, -0.7)]).with_interpolation(TrajectoryInterpolation::CatmullRom);
    let mut pipe = Pipe { path, top: Part::default(), middles: Vec::new(), bottom: Part::default() };
    let mut rng = RngDummy64::default();
    let mut tool = Tool::Variation;
    let mut centered = true;
    let mut dragged: Option<Dragged> = None;

    loop {
        let frame = AppLoop.next_frame().await;
        sprites.update(frame.dt);
        Draw.clear_target(Color::rgb(0.06, 0.07, 0.1));
        let _focus = Draw.focus(WORLD);

        let mouse = Input.mouse_pos_world();
        let on_ui = Draw.with_ui(|ui| ui.memory.is_hovered());
        if !Input.is_down(MouseButton::Left) {
            dragged = None;
        }
        if let Some(Dragged::Point(i)) = dragged {
            pipe.path.points_mut()[i].pos = mouse;
        }
        // The new ones when the path gets longer.
        while pipe.middles.len() < pipe.middles().0 {
            pipe.middles.push(random_part(&mut rng, sprites.middles.len(), sprites.overlays.len()));
        }

        let hovered = pipe.at(mouse).filter(|_| !on_ui);
        // To change the variation of a part, what is on it doesn't matter.
        let overlay = if on_ui || tool == Tool::Variation { None } else { pipe.overlay_at(mouse) };
        let place = |pos: Vec2| if centered { Vec2::ZERO } else { pos };
        if let Some(Dragged::Overlay(part, i)) = dragged
            && let Some((to, pos)) = hovered
        {
            let mut overlay = pipe.part_mut(part).overlays.remove(i);
            overlay.pos = place(pos);
            let overlays = &mut pipe.part_mut(to).overlays;
            overlays.push(overlay);
            dragged = Some(Dragged::Overlay(to, overlays.len() - 1));
        }
        let (left, right) = (Input.is_pressed(MouseButton::Left), Input.is_pressed(MouseButton::Right));
        if left || right {
            let point = pipe.path.points().iter().position(|point| (point.pos - mouse).length() < REACH);
            if let Some(i) = point.filter(|_| left) {
                dragged = Some(Dragged::Point(i));
            } else if let Some((part, i)) = overlay {
                if left {
                    dragged = Some(Dragged::Overlay(part, i));
                } else {
                    pipe.part_mut(part).overlays.remove(i);
                }
            } else if let Some((part, pos)) = hovered {
                match tool {
                    Tool::Variation => {
                        let count = [&sprites.tops, &sprites.middles, &sprites.bottoms][if part == 0 { 0 } else if part + 1 == pipe.count() { 2 } else { 1 }].len();
                        let part = pipe.part_mut(part);
                        part.variation = (part.variation + if left { 1 } else { count - 1 }) % count;
                    }
                    Tool::Overlay(kind) if left => pipe.part_mut(part).overlays.push(Overlay { kind, pos: place(pos) }),
                    Tool::Overlay(_) => {}
                }
            }
        }

        let count = pipe.count();
        for i in 0..count {
            let variations = if i == 0 { &sprites.tops } else if i + 1 == count { &sprites.bottoms } else { &sprites.middles };
            if let Some(texture) = variations[pipe.part(i).variation].value() {
                Down(pipe.draw_part(i)).with_texture(texture).with(Sampler::NEAREST).draw();
            }
        }
        // Over all the parts: they can be on two of them.
        for i in 0..count {
            for overlay in &pipe.part(i).overlays {
                pipe.draw_overlay(i, overlay, &sprites);
            }
        }
        // What a click would do.
        if let Some((part, pos)) = hovered
            && dragged.is_none()
            && overlay.is_none()
        {
            match tool {
                Tool::Variation => pipe.draw_part(part).with_color(Color::rgba(1., 1., 1., 0.2)).draw(),
                Tool::Overlay(kind) => {
                    let _color = Draw.scope_color(Color::rgba(1., 1., 1., 0.5));
                    pipe.draw_overlay(part, &Overlay { kind, pos: place(pos) }, &sprites);
                }
            }
        }
        for point in pipe.path.points() {
            DrawCircle::new(point.pos, 0.018).with_color(Color::WHITE).draw();
        }

        let ui = &mut Draw;
        ui.ui_place_next(PANEL);
        let mut panel = ui.ui_panel(UiVec::ZERO, UiSeparatorAxis::Y);
        panel.ui_title("Click the pipe");
        panel.ui_radios(&mut tool, &tools, UiChoiceLook::List);
        panel.ui_checkbox(&mut centered, "Centered");
        if panel.ui_button("Random").is_clicked() {
            pipe.top = random_part(&mut rng, sprites.tops.len(), 0);
            pipe.bottom = random_part(&mut rng, sprites.bottoms.len(), 0);
            pipe.middles.clear();
        }
        if panel.ui_button("Plain").is_clicked() {
            pipe.top = Part::default();
            pipe.bottom = Part::default();
            pipe.middles.fill(Part::default());
        }
    }
}
