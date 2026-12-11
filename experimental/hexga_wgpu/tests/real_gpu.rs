//! Reads back what a real gpu holds: the updates of a texture, a part at a time.
//!
//! In its own test binary: the gpu is a singleton, and the other tests use the noop backend.
//! Skipped (and says so) when the machine has no adapter.
use hexga::image::ImageOf;
use hexga::prelude::*;
use hexga_wgpu::experimental::{GPU, GpuTexture};
use hexga_wgpu::prelude::*;
use std::future::Future;
use std::ops::DerefMut;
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
fn a_texture_is_updated_a_part_at_a_time_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    // The positions go up: (0, 0) is the bottom left pixel.
    let mut expected = ImageOf::new_uniform(vec2i(5, 4), BLACK);
    let texture = GpuTexture::from(&expected);
    assert_eq!(ImageOf::<RgbaU8>::try_from(&texture).unwrap(), expected);

    // Two rows of two pixels, the top row first.
    let part = Rect2i::new(vec2i(1, 1), vec2i(2, 2));
    assert!(texture.write_pixels(part, &[RED, GREEN, BLUE, WHITE]));
    expected[vec2i(1, 2)] = RED;
    expected[vec2i(2, 2)] = GREEN;
    expected[vec2i(1, 1)] = BLUE;
    expected[vec2i(2, 1)] = WHITE;
    assert_eq!(ImageOf::<RgbaU8>::try_from(&texture).unwrap(), expected, "only the part changed");

    // Refused, and nothing written.
    assert!(!texture.write_pixels(Rect2i::new(vec2i(4, 3), vec2i(2, 2)), &[RED; 4]), "outside of the texture");
    assert!(!texture.write_pixels(Rect2i::new(vec2i(0, 0), vec2i(2, 2)), &[RED; 3]), "a pixel is missing");
    assert_eq!(ImageOf::<RgbaU8>::try_from(&texture).unwrap(), expected);

    // The whole texture, and the corners.
    assert!(texture.write_pixels(Rect2i::new(vec2i(4, 3), Vec2i::ONE), &[GREEN]));
    expected[vec2i(4, 3)] = GREEN;
    assert!(texture.write_pixels(Rect2i::new(vec2i(0, 0), Vec2i::ONE), &[RED]));
    expected[vec2i(0, 0)] = RED;
    assert_eq!(ImageOf::<RgbaU8>::try_from(&texture).unwrap(), expected);
}

#[test]
fn a_gpu_image_shows_every_change_on_a_real_gpu() {
    if !init_gpu() {
        println!("skipped: no gpu adapter");
        return;
    }

    /// What the grid holds, without its policy.
    fn plain(image: &GpuImage) -> ImageOf<RgbaU8> {
        image.image().clone().with_policy(())
    }

    let mut image = GpuImage::new(ImageOf::new_uniform(vec2i(6, 5), BLACK));
    let texture = image.gpu_texture();
    assert_eq!(read(&texture), plain(&image), "created from the image");

    // A rectangle, partly outside: a cropped view.
    {
        let mut view = image.view_mut();
        view.crop(Rect2i::new(vec2i(4, 3), vec2i(5, 5)));
        view.fill_uniform(RED);
    }
    assert!(image.is_dirty());
    assert_eq!(read(&image.gpu_texture()), plain(&image));
    assert!(!image.is_dirty());

    // Two pixels far from each other: the rectangle around them is uploaded.
    image[vec2i(0, 0)] = GREEN;
    image.set(vec2i(5, 4), BLUE);
    assert_eq!(image.dirty_region(), Some(Rect2i::new(vec2i(0, 0), vec2i(6, 5))));
    assert_eq!(read(&image.gpu_texture()), plain(&image));

    // A view of a part.
    {
        let mut view = image.view_mut();
        view.crop(Rect2i::new(vec2i(1, 1), vec2i(3, 2)));
        view.for_each_cells_mut(|(_, pixel)| *pixel = WHITE);
    }
    assert_eq!(image.dirty_region(), Some(Rect2i::new(vec2i(1, 1), vec2i(3, 2))));
    assert_eq!(read(&image.gpu_texture()), plain(&image));

    // The texture stays the same while the size does.
    assert_eq!(image.gpu_texture(), texture);
    // Everything, when nothing tells what changed.
    let swapped = Map::map(plain(&image), |c| RgbaU8::new(c.b, c.r, c.g, 255)).with_policy(DirtyRegion::default());
    *image.deref_mut() = swapped;
    assert_eq!(read(&image.gpu_texture()), plain(&image));
    assert_eq!(image.gpu_texture(), texture);

    // Another size: another texture.
    *image.deref_mut() = ImageOf::<RgbaU8>::new_uniform(vec2i(3, 3), GREEN).with_policy(DirtyRegion::default());
    let resized = image.gpu_texture();
    assert_ne!(resized, texture);
    assert_eq!(read(&resized), plain(&image));
}
