use super::*;

#[derive(Debug)]
pub struct GpuSurface<'a> {
    pub lib_wgpu: wgpu::Surface<'a>,
}
impl<'a> From<wgpu::Surface<'a>> for GpuSurface<'a> {
    fn from(surface: wgpu::Surface<'a>) -> Self {
        Self { lib_wgpu: surface }
    }
}
impl<'a> From<GpuSurface<'a>> for wgpu::Surface<'a> {
    fn from(surface: GpuSurface<'a>) -> Self {
        surface.lib_wgpu
    }
}

#[derive(Debug)]
pub struct GpuSurfaceConfigured<'a> {
    pub(crate) surface: GpuSurface<'a>,
    pub(crate) configuration: wgpu::SurfaceConfiguration,
    /// The size of the frames: the window size.
    ///
    /// Differs from the configured size while the window is being resized, see [`Self::configure`].
    pub(crate) size: Vec2i,
}

impl<'a> GpuSurfaceConfigured<'a> {
    pub fn from_surface(surface: GpuSurface<'a>, size: Vec2i) -> Self {
        let size = size.max(one());
        let configuration = surface.lib_wgpu.get_default_config(&Gpu.adapter(), size.x as _, size.y as _).unwrap();
        surface.lib_wgpu.configure(&Gpu.device(), &configuration);
        Self { surface, configuration, size }
    }

    pub fn surface(&self) -> &GpuSurface<'a> {
        &self.surface
    }

    /// The size the surface is configured with. Can differ from [`GetSize::size`], the size of the frames.
    pub fn surface_size(&self) -> Vec2i {
        vec2i(self.configuration.width as _, self.configuration.height as _)
    }

    /// `true` if the surface is configured with the size of the frames.
    pub fn is_configured(&self) -> bool {
        self.surface_size() == self.size
    }

    /// Reconfigures the surface to the size of the frames. Expensive: it recreates the swapchain.
    ///
    /// Returns `true` if the surface changed.
    pub fn configure(&mut self) -> bool {
        if self.is_configured() {
            return false;
        }
        self.configuration.width = self.size.x as _;
        self.configuration.height = self.size.y as _;
        self.reconfigure();
        true
    }

    /// Applies again the current configuration, e.g. when the surface is outdated or lost.
    pub fn reconfigure(&self) {
        self.surface.lib_wgpu.configure(&Gpu.device(), &self.configuration);
    }
}
impl<'a> AsRef<GpuSurface<'a>> for GpuSurfaceConfigured<'a> {
    fn as_ref(&self) -> &GpuSurface<'a> {
        self.surface()
    }
}

impl<'a> SetSize<int, 2> for GpuSurfaceConfigured<'a> {
    /// Only changes the size of the frames, the surface is not reconfigured (see [`GpuSurfaceConfigured::configure`]),
    /// so it is cheap to call on each resize of the window.
    ///
    /// The size must be at least one on each axis: returns `false` (and does nothing) otherwise.
    fn set_size(&mut self, size: Vector<int, 2>) -> bool {
        if size.max(one()) != size {
            return false;
        }
        self.size = size;
        true
    }
}
impl<'a> GetSize<int, 2> for GpuSurfaceConfigured<'a> {
    /// The size of the frames, see [`GpuSurfaceConfigured::surface_size`] for the configured one.
    fn size(&self) -> Vector<int, 2> {
        self.size
    }
}
