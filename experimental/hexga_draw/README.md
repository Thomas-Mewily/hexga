🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Draw

What can be drawn, and what it is drawn with. There is no rendering api in this crate: `hexga_graphics` (based on wgpu) is one.

- `Drawable<D>`: something that draws itself with the drawer `D`. The shapes of `hexga_math`, and the collections, the pointers and the tuples of drawables.
- `DrawPolygon`: the inside of anything with an `Outline` (points, a closed `Trajectory`, a circle...), convex or not, filled with a color or with textures, stretched or repeated. `DrawOutline`: its edges. `DrawAlong`: a texture all along it, or its triangles (`DrawAlong::triangles_in`) to build something else on it.
- `Drawer`: what draws them, with a stack for each part of its state: the matrix, the viewport, the scissor, the color... It chooses its own types: the texture (`TexturedMeshExtend::Texture`), and the sampler, the shader, the mesh and the font (`DrawerState`). It is made of `DrawerMesh` (the geometry), `DrawerState` (the getters and setters) and `DrawerStack` (the stacks).
- `DrawState`: the color, the thickness, the matrix... of what is drawn: `DrawWith::new(Color::RED, rect)`.

```rust
use hexga_draw::prelude::*;
use hexga_image::prelude::*;
use hexga_math::prelude::*;

/// A house: it can be drawn with any drawer.
struct House {
    pos: Vec2,
}
impl<D: Drawer> Drawable<D> for House {
    type Output = ();
    fn draw_in(&self, drawer: &mut D) {
        let walls = Rect2::new(self.pos, vec2(2., 1.));
        let roof = Triangle::new(self.pos + vec2(0., 1.), self.pos + vec2(2., 1.), self.pos + vec2(1., 2.));
        drawer.quad().rect(walls).color(Color::WHITE);
        drawer.shape(roof).color(Color::RED);
    }
}
```

## The types of a rendering api

A rendering api implements `Drawer`, and `Drawable` for its own types, with the drawers that have them:

```rust,ignore
impl<D: Drawer<Texture = MyTexture>> Drawable<D> for MyTexture { .. }
```

A type that draws itself with a texture asks for the same. With `hexga_graphics`, `GraphicsDrawer` is the bound with all its types.

## Features

What is drawn from the other hexga crates. They are off by default, enable the ones you need or `hexga_all` for all of them (like `hexga_graphics`):

- `hexga_asset`: `Asset` and `File`.
- `hexga_animation`: `Animation`.
- `hexga_time`: `DashedLine`, whose dashes move.
