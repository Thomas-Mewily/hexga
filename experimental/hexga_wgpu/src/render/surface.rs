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
    /// The format the frames are drawn in: the one of the surface, or its sRGB / linear twin (see [`Self::formats`]).
    pub(crate) view_format: wgpu::TextureFormat,
}

impl<'a> GpuSurfaceConfigured<'a> {
    pub fn from_surface(surface: GpuSurface<'a>, size: Vec2i) -> Self {
        let size = Self::fit_gpu(size);
        let mut configuration = surface.lib_wgpu.get_default_config(&Gpu.adapter(), size.x as _, size.y as _).unwrap();
        // The newest frame at each refresh of the screen, without tearing: a frame never waits behind the others. Else (the web,
        // some drivers) the frames wait for the screen one after the other.
        let present_modes = surface.lib_wgpu.get_capabilities(&Gpu.adapter()).present_modes;
        configuration.present_mode = if present_modes.iter().any(|mode| *mode == wgpu::PresentMode::Mailbox) { wgpu::PresentMode::Mailbox } else { wgpu::PresentMode::AutoVsync };
        let view_format = configuration.format;
        let mut configured = Self { surface, configuration, size, view_format };
        // Drawn in sRGB by default, like the pipelines expect it. Some surfaces have no sRGB format (the canvas of WebGPU):
        // the frames are then drawn in the sRGB twin of their format, so the colors are the same everywhere.
        if let Some(srgb) = configured.formats().into_iter().find(|format| format.is_srgb()) {
            configured.use_format(srgb.into());
        }
        configured.reconfigure();
        configured
    }

    /// The formats the frames can be drawn in, on this surface: its own ones, and their sRGB / linear twin when the gpu can
    /// view the frames in another format ([`wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS`]: not WebGL, nor Vulkan on Android).
    ///
    /// Most surfaces have the 8 bits ones. [`TextureFormat::RgbaF16`] is there for HDR screens (and on the web). The
    /// formats hexga doesn't know are not listed.
    pub fn formats(&self) -> Vec<TextureFormat> {
        let capabilities = self.surface.lib_wgpu.get_capabilities(&Gpu.adapter());
        let twins = Gpu.adapter().get_downlevel_capabilities().flags.contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS);
        let mut formats = Vec::new();
        for format in capabilities.formats {
            let candidates = if twins { vec![format, format.add_srgb_suffix(), format.remove_srgb_suffix()] } else { vec![format] };
            for candidate in candidates {
                if let Ok(known) = TextureFormat::try_from(candidate)
                    && !formats.iter().any(|&format| format == known)
                {
                    formats.push(known);
                }
            }
        }
        formats
    }

    /// The format the frames are drawn in. `None` if hexga doesn't know it (see [`Self::lib_wgpu_format`]).
    pub fn format(&self) -> Option<TextureFormat> {
        TextureFormat::try_from(self.view_format).ok()
    }

    /// The format the frames are drawn in, in the gpu library: the one of the views of [`Self::create_frame_view`].
    pub fn lib_wgpu_format(&self) -> wgpu::TextureFormat {
        self.view_format
    }

    /// Draws the frames in this format, one of [`Self::formats`]. Reconfigures the surface.
    ///
    /// Returns `false` (and does nothing) if the surface can't.
    pub fn set_format(&mut self, format: TextureFormat) -> bool {
        if !self.formats().iter().any(|&known| known == format) {
            return false;
        }
        self.use_format(format.into());
        self.reconfigure();
        true
    }

    /// The surface is stored in `view`, or in its twin, viewed as `view`. Doesn't reconfigure.
    fn use_format(&mut self, view: wgpu::TextureFormat) {
        let capabilities = self.surface.lib_wgpu.get_capabilities(&Gpu.adapter());
        let stored = if capabilities.formats.iter().any(|&format| format == view) {
            view
        } else {
            capabilities.formats.into_iter().find(|format| format.remove_srgb_suffix() == view.remove_srgb_suffix()).unwrap_or(view)
        };
        self.configuration.format = stored;
        self.configuration.view_formats = if stored == view { Vec::new() } else { vec![view] };
        self.view_format = view;
    }

    /// The view of a frame of the surface (`get_current_texture`) to draw on: in [`Self::lib_wgpu_format`].
    pub fn create_frame_view(&self, frame: &wgpu::Texture) -> wgpu::TextureView {
        frame.create_view(&wgpu::TextureViewDescriptor { format: Some(self.view_format), ..Default::default() })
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

    /// The biggest frames the gpu can make for a window of this size: at least one pixel, and not bigger than its biggest texture
    /// (a bigger surface is refused). The window then shows them scaled, if the platform does it (the web).
    fn fit_gpu(size: Vec2i) -> Vec2i {
        let max = Gpu.device().limits().max_texture_dimension_2d as int;
        size.max(one()).min(Vec2i::splat(max))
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

    /// How many frames the cpu can prepare before the screen shows them (at least `1`, see [`GpuParam::frame_latency`]).
    /// Reconfigures the surface.
    pub fn set_frame_latency(&mut self, frame_latency: u32) -> &mut Self {
        self.configuration.desired_maximum_frame_latency = Ord::max(frame_latency, 1);
        self.reconfigure();
        self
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
    /// so it is cheap to call on each resize of the window. A size bigger than the biggest texture of the gpu is reduced to it.
    ///
    /// The size must be at least one on each axis: returns `false` (and does nothing) otherwise.
    fn set_size(&mut self, size: Vector<int, 2>) -> bool {
        if size.max(one()) != size {
            return false;
        }
        self.size = Self::fit_gpu(size);
        true
    }
}
impl<'a> GetSize<int, 2> for GpuSurfaceConfigured<'a> {
    /// The size of the frames, see [`GpuSurfaceConfigured::surface_size`] for the configured one.
    fn size(&self) -> Vector<int, 2> {
        self.size
    }
}
