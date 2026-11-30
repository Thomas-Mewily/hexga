use super::*;

mod main_window;
use hexga_event_loop::app::AppProxy;
pub use main_window::*;

pub type AppWindowSurface = GpuSurfaceConfigured<'static>;
pub type AppWindow = hexga_event_loop::window::Window<AppWindowSurface>;

pub(crate) trait WindowInitGpu {
    fn initialize_surface(&mut self, param: &GpuParam, event_loop: &AppInternalEventLoop) -> GpuResult;
    fn configure_surface(&mut self);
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

    fn configure_surface(&mut self) {
        if let Some(mut surface) = self.replace_surface(None) {
            let size = self.size().max(one());
            if surface.size() != size {
                surface.resize(size);
            }
            self.replace_surface(Some(surface));
        }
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

    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            // WebGL doesn't support all of wgpu's features, so if
            // we're building for the web we'll have to disable some.
            required_limits: if cfg!(target_arch = "wasm32") {
                wgpu::Limits::downlevel_webgl2_defaults()
            } else {
                wgpu::Limits::default()
            },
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
    pub use hexga_event_loop::window::traits::WindowAttribute;
}
