🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

## HexGa Graphics

Rendering abstraction on top of wgpu.

## Draw stacks

The matrix, viewport, scissor, sampler, shader, blend mode, color, line thickness and font of the next draws are each on a stack, with the same methods.
For the color: `push_color`, `pop_color`, `dup_color`, `set_color`, `scope_color` (a guard, popped when dropped)
and `scope_color_fn` or `with_color` (popped after a function). See `DrawStackExt` for the whole list.
`ColorMix` is also on a stack: an opacity, a tint, a shift of the hue, the saturation, the contrast, the brightness, more white or more black, for everything drawn (ex: `scope_opacity(0.5)`).

```rust,ignore
{
    let _red = Draw.scope_color(Color::RED);
    Draw.circle().center(vec2(0., 0.)).radius(0.5); // red
} // popped here

Draw.with_color(Color::RED, |pen| { pen.circle().center(vec2(0., 0.)).radius(0.5); });
```

## Rust syntax fragment shaders

`wgsl!` translates a small Rust-like fragment function into WGSL for `Shader::wgsl`:

```rust,ignore
const SOURCE: &str = wgsl! {
    fn fragment(input: Fragment) -> GVec4 {
        let wave: Gfloat = (input.uv0.x * 12.0 + time()).pow_sin(2.0);
        gvec4(0.5 + wave * 0.5, 0.3, 0.8, 1.0) * input.color
    }
};
let shader = Shader::wgsl(SOURCE)?;
```

For a standalone function, use `#[wgsl_shader]` on the same fragment body.
It keeps the Rust function for CPU calls and generates a companion source function:

```rust,ignore
#[wgsl_shader]
fn fragment(input: Fragment) -> GVec4 {
    gvec4(input.uv0.x + input.time, input.uv0.y, 0.5, 1.0)
}
let cpu_color = fragment(Fragment::new(gvec2(0.5, 0.5), GVec4::ONE, 0.0));
let shader = Shader::wgsl(fragment_wgsl())?;
```

The macro accepts Hexga GPU float and vector type names, simple bindings,
arithmetic, field access, constructors, and supported shader functions. It
reports unsupported Rust expressions at compile time. See the `rust_wgsl`
engine example for a runnable shader.

~~Cpu based rendering structure and trait. Can enable the wgpu backend using the "wgpu" flag.~~

## Main Hexga crate

Check `hexga` : <https://crates.io/crates/hexga> if you are interested in a quick start, it regroup multiple hexga crates.
