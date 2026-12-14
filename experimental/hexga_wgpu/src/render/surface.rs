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
    /// The size of the frames: the window size. The surface can be bigger, see [`Self::fit`].
    pub(crate) size: Vec2i,
}

impl<'a> GpuSurfaceConfigured<'a> {
    pub fn from_surface(surface: GpuSurface<'a>, size: Vec2i) -> Self {
        let size = size.max(one());
        let mut configuration = surface.lib_wgpu.get_default_config(&Gpu.adapter(), size.x as _, size.y as _).unwrap();
        // The frames are drawn in sRGB, like the pipelines expect it: the first format of a backend isn't always sRGB.
        if let Some(srgb) = surface.lib_wgpu.get_capabilities(&Gpu.adapter()).formats.into_iter().find(|format| format.is_srgb()) {
            configuration.format = srgb;
        }
        surface.lib_wgpu.configure(&Gpu.device(), &configuration);
        Self { surface, configuration, size }
    }

    pub fn surface(&self) -> &GpuSurface<'a> {
        &self.surface
    }

    /// The size the surface is configured with: at least the one of the frames ([`GetSize::size`]) after [`Self::fit`].
    pub fn surface_size(&self) -> Vec2i {
        vec2i(self.configuration.width as _, self.configuration.height as _)
    }

    /// Where the frame starts in the surface (its top left pixel): not zero when the surface is bigger than the window.
    pub fn frame_origin(&self) -> Vec2i {
        // The window shows the bottom left of a bigger surface, see `can_exceed_window`.
        vec2i(0, Max::max(self.surface_size().y - self.size.y, 0))
    }

    /// The surface can be bigger than the window, which then shows a part of it, not scaled.
    ///
    /// With OpenGL on Windows, wgpu copies the surface on the window pixel by pixel, from their bottom left corners.
    /// The other backends need the exact size, or scale the surface.
    fn can_exceed_window() -> bool {
        cfg!(windows) && Gpu.adapter().get_info().backend == wgpu::Backend::Gl
    }

    /// Makes the surface fit the frames, reconfiguring it (slow) only if needed. Returns `true` if it was reconfigured.
    ///
    /// Call it before each frame while the window is resized. When the surface can be bigger than the window, it is only
    /// reconfigured when it is too small, with some margin, until the window is `settled`: it then gets its exact size.
    pub fn fit(&mut self, settled: bool) -> bool {
        let current = self.surface_size();
        let wanted = if settled || !Self::can_exceed_window() {
            self.size
        } else {
            let max = Gpu.device().limits().max_texture_dimension_2d as int;
            current.map_with(self.size, |current, needed| if current >= needed { current } else { Max::max(Min::min(needed + needed / 2, max), needed) })
        };
        if wanted == current {
            return false;
        }
        self.configuration.width = wanted.x as _;
        self.configuration.height = wanted.y as _;
        self.reconfigure();
        true
    }

    /// Makes the frames readable from the gpu ([`wgpu::TextureUsages::COPY_SRC`]), e.g. for a screenshot. Reconfigures the surface.
    ///
    /// Returns `false` (and does nothing) if the surface doesn't support it.
    pub fn set_readable(&mut self, readable: bool) -> bool {
        let supported = self.surface.lib_wgpu.get_capabilities(&Gpu.adapter()).usages.contains(wgpu::TextureUsages::COPY_SRC);
        if readable && !supported {
            return false;
        }
        self.configuration.usage.set(wgpu::TextureUsages::COPY_SRC, readable);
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
    /// Only changes the size of the frames, the surface is not reconfigured (see [`GpuSurfaceConfigured::fit`]),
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
