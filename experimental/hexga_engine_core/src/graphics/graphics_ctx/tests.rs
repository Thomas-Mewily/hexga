//! Draws on a real gpu, and reads back what is on the window: the textures of an atlas are drawn with their own pixels.
//!
//! The gpu is a singleton: the other tests of the crate that need it use [`init_gpu`] too. Skipped (and say so) when there is no adapter.
use super::*;
use hexga::image::ImageOf;
use hexga_graphics::gpu::experimental::GPU;
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

struct ThreadWaker(std::thread::Thread);
impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs a future on this thread, for at most 20 seconds.
fn block_on<T>(future: impl Future<Output = T>) -> Option<T> {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return Some(value);
        }
        std::thread::park_timeout(Duration::from_millis(10));
    }
    None
}

/// The first adapter that works, initialized once for every test. `false` when there is none, which says so.
pub(crate) fn init_gpu() -> bool {
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ready = *READY.get_or_init(init_gpu_once);
    if !ready {
        println!("skipped: no gpu adapter");
    }
    ready
}

fn init_gpu_once() -> bool {
    // Small pages, so the textures of the tests share a small gpu texture: before the gpu exists, and before any texture.
    TexturePacker.set_page_size(|max_texture_dimension_2d| Ord::min(max_texture_dimension_2d, 64)).expect("no texture yet");

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let Some(Ok(adapter)) = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
        return false;
    };
    println!("adapter: {:?}", adapter.get_info());
    let descriptor = wgpu::DeviceDescriptor { required_features: TextureFormat::optional_features(&adapter), ..Default::default() };
    let Some(Ok((device, queue))) = block_on(adapter.request_device(&descriptor)) else {
        return false;
    };
    GPU.init(GpuContext::from_wgpu(instance, adapter, device, queue)).is_ok()
}

const SIZE: Vec2i = vec2i(4, 4);
const BLACK: RgbaU8 = RgbaU8::new(0, 0, 0, 255);
const RED: RgbaU8 = RgbaU8::new(255, 0, 0, 255);
const GREEN: RgbaU8 = RgbaU8::new(0, 255, 0, 255);
const BLUE: RgbaU8 = RgbaU8::new(0, 0, 255, 255);
const YELLOW: RgbaU8 = RgbaU8::new(255, 255, 0, 255);
const PURPLE: RgbaU8 = RgbaU8::new(128, 0, 128, 255);
const TEAL: RgbaU8 = RgbaU8::new(0, 128, 128, 255);
const OLIVE: RgbaU8 = RgbaU8::new(128, 128, 0, 255);
const ORANGE: RgbaU8 = RgbaU8::new(255, 128, 0, 255);

/// 2x2 pixels, the position of an image goes up: the bottom left one is red.
fn first() -> Image {
    Image::from_fn(vec2i(2, 2), |p| match (p.x, p.y) {
        (0, 0) => RED,
        (1, 0) => GREEN,
        (0, 1) => BLUE,
        _ => YELLOW,
    })
}
/// 2x2 other pixels.
fn second() -> Image {
    Image::from_fn(vec2i(2, 2), |p| match (p.x, p.y) {
        (0, 0) => PURPLE,
        (1, 0) => TEAL,
        (0, 1) => OLIVE,
        _ => ORANGE,
    })
}

fn quad() -> DrawQuad {
    Rect2::NDC
}

/// What the gpu holds, the top row first.
fn read(texture: &wgpu::Texture) -> Vec<RgbaU8> {
    let (width, height) = (texture.width(), texture.height());
    let row_bytes = 4 * width;
    // A row of the copy must be aligned.
    let padded_row_bytes = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = Gpu.device().create_buffer(&wgpu::BufferDescriptor {
        label: Some("read back"),
        size: padded_row_bytes as u64 * height as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = Gpu.device().create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("read back") });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded_row_bytes), rows_per_image: Some(height) } },
        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
    );
    Gpu.queue().submit(Some(encoder.finish()));
    let (sender, receiver) = std::sync::mpsc::channel();
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    Gpu.wait();
    receiver.recv().unwrap().expect("the buffer is mapped");

    let mapped = buffer.slice(..).get_mapped_range();
    let mut pixels = Vec::new();
    for row in mapped.chunks_exact(padded_row_bytes as usize) {
        pixels.extend(row[..row_bytes as usize].chunks_exact(4).map(|p| RgbaU8::new(p[0], p[1], p[2], p[3])));
    }
    drop(mapped);
    buffer.unmap();
    pixels
}

/// Draws the frame that `draw` asks for, on a window of 4x4 pixels (black before), and gives what the gpu holds, the top row first.
/// `None` when there is no gpu.
fn render(draw: impl FnOnce(&mut Graphics)) -> Option<Vec<RgbaU8>> {
    render_with_stats(draw).map(|(pixels, _)| pixels)
}

/// [`render`], with what the gpu drew.
fn render_with_stats(draw: impl FnOnce(&mut Graphics)) -> Option<(Vec<RgbaU8>, DrawStats)> {
    if !init_gpu() {
        return None;
    }
    let mut graphics = Graphics::new();
    graphics.background_color = Color::BLACK;
    let color = Gpu.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("window"),
        size: wgpu::Extent3d { width: SIZE.x as u32, height: SIZE.y as u32, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = color.create_view(&Default::default());
    let depth = RenderTarget::create_depth(SIZE);

    graphics.immediate.clear();
    graphics.immediate.window_size = SIZE;
    graphics.immediate.set_viewport(Viewport { rect: SIZE.to_rect().to_float(), ..Default::default() });
    graphics.immediate.set_scissor(SIZE.to_rect());
    draw(&mut graphics);
    graphics.render_frame(&Window { color: &view, format: wgpu::TextureFormat::Rgba8UnormSrgb, depth: depth.lib_wgpu_view(), size: SIZE, origin: Vec2i::ZERO });
    Some((read(&color), graphics.draw_stats()))
}

/// The color of the pixels of the window, the top row first, within what a filter and the srgb conversions can change.
fn assert_window(pixels: &[RgbaU8], expected: [[RgbaU8; 4]; 4]) {
    let expected: Vec<RgbaU8> = expected.into_iter().flatten().collect();
    let near = |a: RgbaU8, b: RgbaU8| [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)].iter().all(|(a, b)| a.abs_diff(*b) <= 2);
    for (i, (got, want)) in pixels.iter().zip(&expected).enumerate() {
        assert!(near(*got, *want), "pixel {}, {} (from the top left): {got:?} instead of {want:?}\nthe window: {pixels:?}", i % 4, i / 4);
    }
    assert_eq!(pixels.len(), expected.len());
}

#[test]
fn a_texture_of_the_atlas_is_drawn_with_its_own_pixels() {
    if !init_gpu() {
        return;
    }
    // Both in the same gpu texture, next to each other.
    let (a, b) = (Texture::from(&first()), Texture::from(&second()));
    assert!(a.is_atlased() && b.is_atlased());
    assert_eq!(a.raw(), b.raw());

    let sharp = |texture: &Texture| TextureSampled::new(texture.clone_handle(), Sampler::NEAREST);
    let Some(pixels) = render(|g| { g.quad().rect(quad()).texture(sharp(&a)); }) else { return };
    assert_window(&pixels, [[BLUE, BLUE, YELLOW, YELLOW], [BLUE, BLUE, YELLOW, YELLOW], [RED, RED, GREEN, GREEN], [RED, RED, GREEN, GREEN]]);

    let Some(pixels) = render(|g| { g.quad().rect(quad()).texture(sharp(&b)); }) else { return };
    assert_window(&pixels, [[OLIVE, OLIVE, ORANGE, ORANGE], [OLIVE, OLIVE, ORANGE, ORANGE], [PURPLE, PURPLE, TEAL, TEAL], [PURPLE, PURPLE, TEAL, TEAL]]);

    // Several in the same frame, with the same gpu texture: the left half of the window and its right half.
    let left = Rect2::new(vec2(-1., -1.), vec2(1., 2.));
    let right = Rect2::new(vec2(0., -1.), vec2(1., 2.));
    let Some(pixels) = render(|g| {
        g.quad().rect(left).texture(sharp(&a));
        g.quad().rect(right).texture(sharp(&b));
    }) else {
        return;
    };
    assert_window(&pixels, [[BLUE, YELLOW, OLIVE, ORANGE], [BLUE, YELLOW, OLIVE, ORANGE], [RED, GREEN, PURPLE, TEAL], [RED, GREEN, PURPLE, TEAL]]);
}

#[test]
fn the_address_of_the_sampler_is_the_one_of_the_texture_and_not_of_the_gpu_texture() {
    if !init_gpu() {
        return;
    }
    let (a, _b) = (Texture::from(&first()), Texture::from(&second()));
    assert!(a.is_atlased());
    // Twice the texture on the window.
    let twice = |sampler: Sampler| render(|g| { g.quad().rect(quad()).texture(DrawTexture::new(TextureSampled::new(a.clone_handle(), sampler)).with_uv(Rect2::new(Vec2::ZERO, vec2(2., 2.)))); });

    if let Some(pixels) = twice(Sampler::NEAREST.with_address(SamplerAddress::Repeat)) {
        assert_window(&pixels, [[BLUE, YELLOW, BLUE, YELLOW], [RED, GREEN, RED, GREEN], [BLUE, YELLOW, BLUE, YELLOW], [RED, GREEN, RED, GREEN]]);
    }
    if let Some(pixels) = twice(Sampler::NEAREST.with_address(SamplerAddress::MirrorRepeat)) {
        assert_window(&pixels, [[BLUE, YELLOW, YELLOW, BLUE], [RED, GREEN, GREEN, RED], [RED, GREEN, GREEN, RED], [BLUE, YELLOW, YELLOW, BLUE]]);
    }
    // The border is repeated, not what is next to the texture in the gpu texture: also when the pixels are blended.
    for sampler in [Sampler::NEAREST, Sampler::LINEAR] {
        if let Some(pixels) = twice(sampler) {
            assert_window(&pixels, [[BLUE, YELLOW, YELLOW, YELLOW], [RED, GREEN, GREEN, GREEN], [RED, GREEN, GREEN, GREEN], [RED, GREEN, GREEN, GREEN]]);
        }
    }
}

#[test]
fn each_texture_of_a_draw_call_is_read_in_its_own_place() {
    if !init_gpu() {
        return;
    }
    // Two flat colors, in the same gpu texture: the shader reads the red of the first, and the green of the second.
    let flat = |color: RgbaU8| Texture::from(&Image::from_fn(vec2i(2, 2), |_| color));
    let (first, second) = (flat(RgbaU8::new(200, 10, 10, 255)), flat(RgbaU8::new(30, 100, 30, 255)));
    assert_eq!(first.raw(), second.raw());
    let Ok(shader) = Shader::wgsl("fn fragment(in: Fragment) -> vec4<f32> { return vec4<f32>(sample_0(in.uv0).r, sample_1(in.uv1).g, 0.0, 1.0); }") else {
        panic!("the shader is valid");
    };
    assert!(shader.is_wgsl());
    assert_eq!(shader.shader_language(), ShaderLanguage::Wgsl);

    for (slot_0, slot_1, expected) in [(&first, &second, RgbaU8::new(200, 100, 0, 255)), (&second, &first, RgbaU8::new(30, 10, 0, 255))] {
        let Some(pixels) = render(|g| {
            g.with_shader(shader.clone(), [GVec4::ZERO; MAX_SHADER_PARAMS], |g| { g.quad().rect(quad()).textures([DrawTexture::new(slot_0), DrawTexture::new(slot_1), DrawTexture::NONE, DrawTexture::NONE]); });
        }) else {
            return;
        };
        assert_window(&pixels, [[expected; 4]; 4]);
    }
}

#[test]
fn a_whole_gpu_texture_and_a_render_target_are_drawn_as_a_texture() {
    if !init_gpu() {
        return;
    }
    // Not in the atlas: the whole gpu texture is the texture.
    let alone = Texture::from(GpuTexture::from(&first()));
    assert!(!alone.is_atlased());
    let Some(pixels) = render(|g| { g.quad().rect(quad()).texture(TextureSampled::new(alone.clone_handle(), Sampler::NEAREST)); }) else { return };
    assert_window(&pixels, [[BLUE, BLUE, YELLOW, YELLOW], [BLUE, BLUE, YELLOW, YELLOW], [RED, RED, GREEN, GREEN], [RED, RED, GREEN, GREEN]]);

    // An image on its own rectangle: from the origin, one unit for each pixel. Only its bottom left pixel is on the window.
    let image = Sampled::new(GpuImage::new(first()), Sampler::NEAREST);
    let Some(pixels) = render(|g| image.draw_in(g)) else { return };
    assert_window(&pixels, [[BLACK, BLACK, RED, RED], [BLACK, BLACK, RED, RED], [BLACK; 4], [BLACK; 4]]);

    // Drawn on a target, then the target on the window.
    let target = RenderTarget::new(vec2i(2, 2));
    let Some(pixels) = render(|g| {
        g.with_render_target(target.clone(), |g| { g.quad().rect(Rect2::NDC).color(Color::RED); });
        g.quad().rect(quad()).texture(TextureSampled::new(Texture::from(&target), Sampler::NEAREST));
    }) else {
        return;
    };
    assert_window(&pixels, [[RED; 4]; 4]);
}

#[test]
fn each_blend_mode_combines_the_source_and_the_destination() {
    const WHITE: RgbaU8 = RgbaU8::new(255, 255, 255, 255);
    const CYAN: RgbaU8 = RgbaU8::new(0, 255, 255, 255);
    let color = |src: BlendFactor, dst: BlendFactor, operation: BlendOperation| BlendMode::ALPHA.with_color(BlendComponent::new(src, dst, operation));
    let (zero, one) = (BlendFactor::Zero, BlendFactor::One);
    // Cyan is drawn over yellow.
    for (mode, expected) in [
        (BlendMode::OPAQUE, CYAN),
        (BlendMode::ALPHA, CYAN),
        (BlendMode::PREMULTIPLIED_ALPHA, CYAN),
        (BlendMode::ADDITIVE, WHITE),
        (color(BlendFactor::Dst, zero, BlendOperation::Add), GREEN),
        (color(BlendFactor::OneMinusDst, zero, BlendOperation::Add), BLUE),
        (color(one, one, BlendOperation::Subtract), BLUE),
        (color(one, one, BlendOperation::ReverseSubtract), RED),
        // The factors are not used.
        (color(zero, zero, BlendOperation::Min), GREEN),
        (color(zero, zero, BlendOperation::Max), WHITE),
    ] {
        let Some(pixels) = render(|graphics| {
            graphics.quad().rect(quad()).color(Color::YELLOW);
            graphics.quad().rect(quad()).color(Color::CYAN).with(mode);
        }) else {
            return;
        };
        assert!(pixels.iter().all(|pixel| *pixel == expected), "{mode:?}: {:?} instead of {expected:?}", pixels[0]);
    }
}

#[test]
fn each_depth_test_compares_with_the_depth_of_the_target() {
    let at = |depth: float, color: Color, test: DepthTest| {
        move |graphics: &mut Graphics| {
            graphics.set_depth_test(test);
            graphics.quad().rect(quad()).with(Mat4::from_translation(vec4(0., 0., depth, 0.))).color(color);
        }
    };
    let (near, middle, far) = (0.25, 0.5, 0.75);
    // Red is drawn over green, which is in the middle: is it visible when it is near, at the same depth, far?
    for (test, expected) in [
        (DepthTest::Disabled, [true, true, true]),
        (DepthTest::Never, [false, false, false]),
        (DepthTest::Less, [true, false, false]),
        (DepthTest::Equal, [false, true, false]),
        (DepthTest::LessEqual, [true, true, false]),
        (DepthTest::Greater, [false, false, true]),
        (DepthTest::NotEqual, [true, false, true]),
        (DepthTest::GreaterEqual, [false, true, true]),
        (DepthTest::Always, [true, true, true]),
    ] {
        for (depth, visible) in [near, middle, far].into_iter().zip(expected) {
            let Some(pixels) = render(|graphics| {
                at(middle, Color::GREEN, DepthTest::Always)(graphics);
                at(depth, Color::RED, test)(graphics);
            }) else {
                return;
            };
            let expected = if visible { RED } else { GREEN };
            assert!(pixels.iter().all(|pixel| *pixel == expected), "{test:?} at {depth}: {:?}", pixels[0]);
        }
    }

    // Only `Always` writes the depth: blue is then behind red, or still in front of the green.
    for (test, expected) in [(DepthTest::Always, RED), (DepthTest::Disabled, BLUE)] {
        let pixels = render(|graphics| {
            at(far, Color::GREEN, DepthTest::Always)(graphics);
            at(near, Color::RED, test)(graphics);
            at(middle, Color::BLUE, DepthTest::Less)(graphics);
        });
        assert!(pixels.expect("the gpu is ready").iter().all(|pixel| *pixel == expected), "{test:?}");
    }
}

#[test]
fn the_textures_of_a_gpu_texture_and_what_has_none_are_drawn_together() {
    if !init_gpu() {
        return;
    }
    let (a, b) = (Texture::from(&first()), Texture::from(&second()));
    assert!(a.raw() == b.raw() && a.raw() == Texture::white_pixel().raw());
    let sharp = |texture: &Texture| TextureSampled::new(texture.clone_handle(), Sampler::NEAREST);
    let part = |x: float, y: float| Rect2::new(vec2(x, y), vec2(1., 1.));
    let scene = |g: &mut Graphics| {
        g.quad().rect(part(-1., -1.)).color(Color::RED);
        g.quad().rect(part(0., -1.)).texture(sharp(&a));
        g.quad().rect(part(-1., 0.)).texture(sharp(&b));
        // Only the right half of the texture, over the green.
        g.quad().rect(part(0., 0.)).color(Color::GREEN);
        g.quad().rect(part(0., 0.)).texture(DrawTexture::new(sharp(&b)).with_uv(Rect2::new(vec2(0.5, 0.), vec2(0.5, 1.))));
    };
    let Some((pixels, stats)) = render_with_stats(scene) else { return };
    assert_eq!((stats.draw_calls, stats.vertices, stats.indices), (1, 20, 30));
    assert_window(&pixels, [[OLIVE, ORANGE, ORANGE, ORANGE], [PURPLE, TEAL, TEAL, TEAL], [RED, RED, BLUE, YELLOW], [RED, RED, RED, GREEN]]);

    // The same, with a shader: not joined.
    let Some((separate, stats)) = render_with_stats(|g| g.with_shader(Shader::default(), [GVec4::ZERO; MAX_SHADER_PARAMS], scene)) else { return };
    assert_eq!(stats.draw_calls, 5);
    assert_eq!(pixels, separate);
}

#[test]
fn what_would_not_be_drawn_the_same_is_not_drawn_together() {
    if !init_gpu() {
        return;
    }
    let (a, b) = (Texture::from(&first()), Texture::from(&second()));
    let draw_calls = |second: &dyn Fn(&mut Graphics)| {
        let stats = render_with_stats(|g| {
            g.quad().rect(quad()).texture(TextureSampled::new(a.clone_handle(), Sampler::NEAREST));
            second(g);
        });
        stats.expect("the gpu is ready").1.draw_calls
    };
    let b = |sampler: Sampler| TextureSampled::new(b.clone_handle(), sampler);
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).texture(b(Sampler::NEAREST)); }), 1);
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).texture(b(Sampler::LINEAR)); }), 2);
    // Outside of the texture: its address is needed.
    let twice = DrawTexture::new(b(Sampler::NEAREST.with_address(SamplerAddress::Repeat))).with_uv(Rect2::new(Vec2::ZERO, vec2(2., 2.)));
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).texture(twice.clone()); }), 2);
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).with(Mat4::from_translation(vec4(1., 0., 0., 0.))).color(Color::RED); }), 2);
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).with(BlendMode::ADDITIVE); }), 2);
    // Another gpu texture.
    let alone = Texture::from(GpuTexture::from(&first()));
    assert_eq!(draw_calls(&|g| { g.quad().rect(quad()).texture(TextureSampled::new(alone.clone_handle(), Sampler::NEAREST)); }), 2);
    // A clear is between them.
    assert_eq!(draw_calls(&|g| { g.clear_target(Color::BLACK); g.quad().rect(quad()).texture(b(Sampler::NEAREST)); }), 3);
}

#[test]
fn a_scissor_that_cuts_nothing_does_not_split_the_draw_calls() {
    if !init_gpu() {
        return;
    }
    // Each quarter of the window has its own scissor, that has its geometry: like the elements of a ui.
    let quarter = |g: &mut Graphics, pos: Vec2i, color: Color, size: float| {
        g.set_scissor(Rect2i::new(pos, vec2i(2, 2)));
        let center = vec2((pos.x + 1) as float / 2. - 1., 1. - (pos.y + 1) as float / 2.);
        g.quad().pos(center - Vec2::splat(size / 2.)).size(Vec2::splat(size)).color(color);
    };
    let corners = [(vec2i(0, 0), Color::RED), (vec2i(2, 0), Color::GREEN), (vec2i(0, 2), Color::BLUE), (vec2i(2, 2), Color::YELLOW)];
    let Some((pixels, stats)) = render_with_stats(|g| corners.iter().for_each(|&(pos, color)| quarter(g, pos, color, 1.))) else { return };
    assert_eq!(stats.draw_calls, 1);
    assert_window(&pixels, [[RED, RED, GREEN, GREEN], [RED, RED, GREEN, GREEN], [BLUE, BLUE, YELLOW, YELLOW], [BLUE, BLUE, YELLOW, YELLOW]]);

    // Bigger than their scissor: each one is cut by its own.
    let Some((pixels, stats)) = render_with_stats(|g| corners.iter().for_each(|&(pos, color)| quarter(g, pos, color, 4.))) else { return };
    assert_eq!(stats.draw_calls, 4);
    assert_window(&pixels, [[RED, RED, GREEN, GREEN], [RED, RED, GREEN, GREEN], [BLUE, BLUE, YELLOW, YELLOW], [BLUE, BLUE, YELLOW, YELLOW]]);
}
