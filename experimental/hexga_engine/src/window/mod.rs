use super::*;

mod main_window;
use crate::event_loop::app::AppProxy;
pub use main_window::*;

pub use hexga_engine_core::window::{AppWindow, AppWindowSurface};

pub(crate) trait WindowInitGpu {
    fn initialize_surface(&mut self, param: &GpuParam, event_loop: &AppInternalEventLoop) -> GpuResult;
    /// Follows the size of the window. Cheap: the surface only changes with [`Self::fit_surface`].
    fn resize_surface(&mut self);
    /// See [`GpuSurfaceConfigured::fit`]. Returns `true` if the surface changed.
    fn fit_surface(&mut self, settled: bool) -> bool;
}

impl WindowInitGpu for AppWindow {
    fn initialize_surface(&mut self, param: &GpuParam, event_loop: &AppInternalEventLoop) -> GpuResult {
        let size = self.size().max(one());

        if Gpu::is_not_init() {
            let instance = GpuInstance::new(&param.instance);
            let surface = instance.lib_wgpu.create_surface(self.lib_winit_window())?.into();

            async_init_gpu_in_proxy(instance, param.clone(), surface, event_loop.proxy().clone()).spawn();

            Ok(())
        } else {
            let surface = Gpu.instance().create_surface(self.lib_winit_window())?.into();
            event_loop.send_event(AppEventCustom::Custom(AppCustomEvent::SurfaceReady(surface)));
            Ok(())
        }
    }

    fn resize_surface(&mut self) {
        if let Some(mut surface) = self.replace_surface(None) {
            surface.set_size(self.size().max(one()));
            self.replace_surface(Some(surface));
        }
    }

    fn fit_surface(&mut self, settled: bool) -> bool {
        let Some(mut surface) = self.replace_surface(None) else {
            return false;
        };
        surface.set_size(self.size().max(one()));
        let changed = surface.fit(settled);
        self.replace_surface(Some(surface));
        changed
    }
}

pub(crate) async fn async_init_gpu_in_proxy(instance: GpuInstance, param: GpuParam, surface: GpuSurface<'static>, proxy: AppInternalProxy) {
    match async_init_gpu(instance, param, surface).await {
        Ok((surface, gpu)) => {
            proxy.send_event(AppEventCustom::Custom(AppCustomEvent::GpuReady(gpu)));
            proxy.send_event(AppEventCustom::Custom(AppCustomEvent::SurfaceReady(surface)));
        }
        Err(e) => {
            proxy.send_event(AppEventCustom::Custom(AppCustomEvent::GpuError(e)));
        }
    };
}

pub(crate) async fn async_init_gpu(instance: GpuInstance, param: GpuParam, surface: GpuSurface<'static>) -> GpuResult<(GpuSurface<'static>, GpuContext)> {
    let compatible_surface = Some(&surface.lib_wgpu);

    let adapter = instance
        .lib_wgpu
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: param.power_preference.into(),
            force_fallback_adapter: false,
            // Request an adapter which can render to our surface
            compatible_surface,
        })
        .await?;

    let info = adapter.get_info();
    info!("gpu: {} ({:?}, {:?} backend)", info.name, info.device_type, info.backend);

    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: None,
            // What the texture formats need (16 bits...), when the adapter has it: a format the adapter can't handle is refused when used.
            required_features: TextureFormat::optional_features(&adapter),
            // WebGL and the phones don't support all of wgpu's features, so if
            // we're building for them we'll have to disable some.
            required_limits: if cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios")) {
                wgpu::Limits::downlevel_webgl2_defaults()
            } else {
                wgpu::Limits::default()
            }
            // The biggest textures the gpu can make, not the ones of the limits above (2048 pixels for WebGL): the surface is as
            // big as the window, and a phone in fullscreen is higher than that.
            .using_resolution(adapter.limits()),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off,
        })
        .await?;

    let gpu = GpuContext::from_wgpu(instance.into(), adapter, device, queue);

    Ok((surface, gpu))
}

pub mod prelude {
    pub(crate) use super::AppWindow;
    pub use super::main_window::CurrentWindow;
    pub use super::traits::*;
}

pub mod traits {
    pub(crate) use super::WindowInitGpu;
    /// Window title, icon... Implemented by [`AppParam`](crate::app::AppParam).
    pub use crate::event_loop::window::traits::WindowAttribute;
}
