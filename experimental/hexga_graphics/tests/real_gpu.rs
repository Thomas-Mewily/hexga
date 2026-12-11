//! Reads back what a real gpu holds in the texture atlas.
//!
//! In its own test binary: the gpu is a singleton. Skipped (and says so) when the machine has no adapter.
use hexga::image::ImageOf;
use hexga::prelude::*;
use hexga_graphics::gpu::experimental::{GPU, GpuTexture};
use hexga_graphics::gpu::prelude::*;
use hexga_graphics::prelude::*;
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
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let Some(Ok(adapter)) = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())) else {
        return false;
    };
    println!("adapter: {:?}", adapter.get_info());
    let Some(Ok((device, queue))) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())) else {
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
