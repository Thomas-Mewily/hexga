//! Reads back what a real gpu holds in the texture atlas.
//!
//! In its own test binary: the gpu is a singleton. Skipped (and says so) when the machine has no adapter.
use hexga::image::ImageOf;
use hexga::prelude::*;
use hexga_graphics::gpu::experimental::{GPU, GpuTexture};
use hexga_graphics::gpu::prelude::*;
use hexga_graphics::prelude::*;
use hexga_graphics::texture::AtlasInUse;
use hexga_graphics::wgpu;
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

/// The first adapter that works, initialized once for every test. `false` when there is none.
fn init_gpu() -> bool {
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *READY.get_or_init(init_gpu_once)
}

fn init_gpu_once() -> bool {
    // Small pages, to read them back quickly: before the gpu exists, and before any texture.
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


const BLACK: RgbaU8 = RgbaU8::new(0, 0, 0, 255);
const RED: RgbaU8 = RgbaU8::new(255, 0, 0, 255);
const GREEN: RgbaU8 = RgbaU8::new(0, 255, 0, 255);
const BLUE: RgbaU8 = RgbaU8::new(0, 0, 255, 255);
const WHITE: RgbaU8 = RgbaU8::new(255, 255, 255, 255);

/// What the gpu holds, read back.
fn read(texture: &GpuTexture) -> ImageOf<RgbaU8> {
    ImageOf::<RgbaU8>::try_from(texture).expect("the texture can be read back")
}


#[test]
fn atlased_textures_keep_their_own_pixels_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    let red = ImageOf::new_uniform(vec2i(3, 2), RED);
    let green = ImageOf::from_fn(vec2i(2, 4), |p| if p.x == 0 { GREEN } else { BLUE });
    let (a, b) = (Texture::from(&red), Texture::from(&green));
    assert!(a.is_atlased() && b.is_atlased());
    assert_eq!(a.raw(), b.raw(), "small textures share a page");

    // Each reads back as what it was made from, whatever its place in the page.
    assert_eq!(ImageOf::<RgbaU8>::try_from(&a).unwrap(), red);
    assert_eq!(ImageOf::<RgbaU8>::try_from(&b).unwrap(), green);

    // Updating one doesn't touch the other, nor what is around it.
    let white = ImageOf::new_uniform(vec2i(3, 2), WHITE);
    assert!(a.update(&white));
    assert_eq!(ImageOf::<RgbaU8>::try_from(&a).unwrap(), white);
    assert_eq!(ImageOf::<RgbaU8>::try_from(&b).unwrap(), green);
    assert!(!a.update(&green), "a texture is not resized");
    assert!(!a.write_pixels(Rect2i::new(vec2i(2, 0), vec2i(2, 1)), &[BLACK; 2]));
    assert_eq!(ImageOf::<RgbaU8>::try_from(&b).unwrap(), green);

    // A place given back is cleared for the next texture.
    let rect = b.rect();
    drop(b);
    let c = Texture::<RgbaU8>::new(rect.size);
    assert_eq!(ImageOf::<RgbaU8>::try_from(&c).unwrap(), ImageOf::new_uniform(rect.size, RgbaU8::new(0, 0, 0, 0)));
}

#[test]
fn an_atlased_texture_has_a_margin_copied_from_its_border_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    // A column of 3 pixels: red, green, blue from the bottom, 2 wide.
    let image = ImageOf::from_fn(vec2i(2, 3), |p| [RED, GREEN, BLUE][p.y as usize]);
    let texture = Texture::from(&image);
    assert!(texture.is_atlased());
    // Around it, and between it and the other textures of the page.
    let check = |texture: &Texture| {
        let page = read(texture.raw());
        let (pos, size) = (texture.rect().pos, texture.size());
        for y in -1..=size.y {
            for x in -1..=size.x {
                let inside = vec2i(Ord::clamp(x, 0, size.x - 1), Ord::clamp(y, 0, size.y - 1));
                assert_eq!(page[pos + vec2i(x, y)], page[pos + inside], "margin pixel {x}, {y}");
            }
        }
    };
    check(&texture);

    // The margin follows an update of a part that touches the border, and of the whole texture.
    assert!(texture.write_pixels(Rect2i::new(vec2i(1, 0), vec2i(1, 2)), &[WHITE, WHITE]));
    check(&texture);
    assert!(texture.update(&ImageOf::from_fn(vec2i(2, 3), |p| if p.x == p.y { WHITE } else { BLACK })));
    check(&texture);

    // A texture of its own has no margin: nothing around it.
    let page = TexturePacker.page_size();
    let big = Texture::<RgbaU8>::new(vec2i(page.x / 2 + 1, 2));
    assert!(!big.is_atlased());
    assert_eq!(big.raw().size(), big.size());
}

#[test]
fn a_float_texture_has_its_own_atlas_and_is_updated_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    let colors = [RgbaF32::new(1., 0., 0., 1.), RgbaF32::new(0., 0.5, 0., 1.), RgbaF32::new(0., 0., 0.25, 1.)];
    let image = ImageOf::from_fn(vec2i(3, 1), |p| colors[p.x as usize]);
    let texture = Texture::from(&image);
    assert!(texture.is_atlased());
    assert_eq!(TextureFormat::try_from(texture.raw().lib_wgpu.format()), Ok(TextureFormat::RgbaF32));
    // Not the atlas of the bytes.
    let bytes = Texture::<RgbaU8>::new(vec2i(3, 1));
    assert_ne!(texture.raw(), bytes.raw());

    assert!(texture.update(&image));
    assert!(!texture.write_pixels(Rect2i::new(vec2i(3, 0), Vec2i::ONE), &[colors[0]]));
}

/// What the gpu holds, read back as it is stored, for any format: the page of a texture, one texel after the other.
fn read_texels<T: Copy>(texture: &GpuTexture, texel: impl Fn(&[u8]) -> T) -> ImageOf<T> {
    let raw = &texture.lib_wgpu;
    let (width, height) = (raw.width(), raw.height());
    let texel_bytes = raw.format().block_copy_size(None).expect("a color format");
    let row_bytes = texel_bytes * width;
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
        wgpu::TexelCopyTextureInfo { texture: raw, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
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
    let mut texels = Vec::new();
    for row in mapped.chunks_exact(padded_row_bytes as usize) {
        texels.extend(row[..row_bytes as usize].chunks_exact(texel_bytes as usize).map(&texel));
    }
    drop(mapped);
    buffer.unmap();
    ImageOf::try_from_vec(vec2i(width as int, height as int), texels).expect("one texel for each position")
}

fn rgba_f32(bytes: &[u8]) -> RgbaF32 {
    let channel = |i: usize| f32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap());
    RgbaF32::new(channel(0), channel(1), channel(2), channel(3))
}

fn rgba_u16(bytes: &[u8]) -> RgbaU16 {
    let channel = |i: usize| u16::from_le_bytes(bytes[2 * i..2 * i + 2].try_into().unwrap());
    RgbaU16::new(channel(0), channel(1), channel(2), channel(3))
}

fn close(a: RgbaF32, b: RgbaF32) -> bool {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)].iter().all(|(a, b)| (a - b).abs() < 1e-5)
}

#[test]
fn the_pages_are_the_size_that_was_asked_before_the_first_texture_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    let side = TexturePacker.page_size();
    assert_eq!(side.x, side.y);
    assert!(side.x <= 64, "the page size was set when the test started: {side:?}");
    let texture = Texture::<RgbaU8>::new(vec2i(3, 3));
    assert_eq!(texture.raw().size(), side);
    // Textures are in the atlas now: too late to change it.
    assert_eq!(TexturePacker.set_page_size(|max| max), Err(AtlasInUse));
    assert!(TexturePacker.page_len() >= 1);
}

#[test]
fn a_converted_pixel_is_stored_as_its_rgba_texel_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    // The colors of a hsla image, and of a rgba image of 64 bits floats, are the floats of a rgba texture.
    let hues = [HslaF32::RED, HslaF32::GREEN, HslaF32::BLUE, HslaF32::hsla(0.3, 0., 0.5, 0.25)];
    let hsla = ImageOf::from_fn(vec2i(4, 1), |p| hues[p.x as usize]);
    let texture = Texture::from(&hsla);
    assert!(texture.is_atlased());
    let page = read_texels(texture.raw(), rgba_f32);
    let (pos, size) = (texture.rect().pos, texture.size());
    for x in 0..size.x {
        assert!(close(page[pos + vec2i(x, 0)], hues[x as usize].to_rgba_f32()), "texel {x}: {:?}", page[pos + vec2i(x, 0)]);
    }
    assert!(close(page[pos], RgbaF32::new(1., 0., 0., 1.)));
    assert!(close(page[pos + vec2i(1, 0)], RgbaF32::new(0., 1., 0., 1.)));
    // The margin is the border, converted like it.
    assert!(close(page[pos + vec2i(-1, 0)], page[pos]));
    assert!(close(page[pos + vec2i(size.x, 0)], page[pos + vec2i(size.x - 1, 0)]));

    let wide = Texture::from(&ImageOf::from_fn(vec2i(2, 2), |p| RgbaF64::new(0.1 * (p.x + 1) as f64, 0.5, 0.25 * (p.y + 1) as f64, 1.)));
    // The same atlas as the other pixels that are stored as 32 bits floats.
    assert_eq!(wide.raw(), texture.raw());
    let page = read_texels(wide.raw(), rgba_f32);
    let pos = wide.rect().pos;
    assert!(close(page[pos + vec2i(1, 1)], RgbaF32::new(0.2, 0.5, 0.5, 1.)));
    assert!(close(page[pos], RgbaF32::new(0.1, 0.5, 0.25, 1.)));

    // Updated as well: the pixels are converted when they are written.
    assert!(wide.write_pixels(Rect2i::new(vec2i(1, 0), Vec2i::ONE), &[RgbaF64::new(0.75, 0., 0., 0.5)]));
    let page = read_texels(wide.raw(), rgba_f32);
    assert!(close(page[pos + vec2i(1, 0)], RgbaF32::new(0.75, 0., 0., 0.5)));
    assert!(close(page[pos], RgbaF32::new(0.1, 0.5, 0.25, 1.)), "the other texels are kept");
}

#[test]
fn a_texture_of_16_bits_keeps_every_bit_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }
    if !TextureFormat::RgbaU16.is_supported() {
        println!("skipped: the gpu doesn't have 16 bits formats");
        return;
    }

    let image = ImageOf::from_fn(vec2i(3, 2), |p| RgbaU16::new(p.x as u16 * 20000 + 1, p.y as u16 * 30000 + 2, 65535 - p.x as u16, 12345));
    let texture = Texture::from(&image);
    assert!(texture.is_atlased());
    assert_eq!(TextureFormat::try_from(texture.raw().lib_wgpu.format()), Ok(TextureFormat::RgbaU16));
    let page = read_texels(texture.raw(), rgba_u16);
    let pos = texture.rect().pos;
    for p in [vec2i(0, 0), vec2i(1, 0), vec2i(2, 0), vec2i(0, 1), vec2i(1, 1), vec2i(2, 1)] {
        assert_eq!(page[pos + p], image[p], "texel {p:?}");
    }
    // Not the atlas of the 8 bits.
    assert_ne!(texture.raw(), Texture::<RgbaU8>::new(vec2i(3, 2)).raw());
}
