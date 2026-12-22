use super::*;

#[derive(Debug, Clone)]
pub struct GpuInstance {
    pub lib_wgpu: wgpu::Instance,
}
impl<'a> From<wgpu::Instance> for GpuInstance {
    fn from(surface: wgpu::Instance) -> Self {
        Self { lib_wgpu: surface }
    }
}
impl<'a> From<GpuInstance> for wgpu::Instance {
    fn from(surface: GpuInstance) -> Self {
        surface.lib_wgpu
    }
}
impl GpuInstance {
    pub fn new(desc: &GpuInstanceDescriptor) -> Self {
        Self {
            lib_wgpu: wgpu::Instance::new(&wgpu::InstanceDescriptor {
                // `WGPU_BACKEND` (ex: `vulkan`, `dx12`, `metal`, `gl`) replaces them without changing the code, like in the wgpu
                // examples: to compare the backends.
                backends: wgpu::Backends::from_env().unwrap_or(desc.backends.into()),
                flags: desc.lib_wgpu.flags,
                backend_options: desc.lib_wgpu.backend_options.clone(),
            }),
        }
    }
}

#[non_exhaustive]
#[derive(Default, Debug, Clone, PartialEq)]
pub struct GpuInstanceDescriptor {
    pub backends: GpuBackendFlags,
    pub lib_wgpu: WgpuInstanceDescriptor,
}

impl PartialEq for WgpuInstanceDescriptor {
    fn eq(&self, other: &Self) -> bool {
        // Todo : also take into consideration the backend_options?
        self.flags == other.flags
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Default)]
pub struct WgpuInstanceDescriptor {
    /// Flags to tune the behavior of the instance.
    pub flags: wgpu::InstanceFlags,
    /// Options the control the behavior of various backends.
    pub backend_options: wgpu::BackendOptions,
}

/// By default, the flags are the native backends (Vulkan, Metal, DirectX 12, WebGPU), and OpenGL / WebGL when none of
/// them can be used.
#[bit_index(default = Self::Primary | Self::Secondary)]
#[repr(u8)]
pub enum GpuBackend {
    // No operation
    Noop,
    /// Supported on Windows, Linux/Android, and macOS/iOS via Vulkan Portability (with the Vulkan feature enabled)
    Vulkan,

    /// Supported on Linux/Android, the web through webassembly via WebGL, and Windows and
    /// macOS/iOS via ANGLE
    Gl,
    /// Supported on macOS and iOS.
    Metal,
    /// Supported on Windows 10 and later
    Dx12,

    /// Supported when targeting the web through WebAssembly with the `webgpu` feature enabled.
    BrowserWebgpu,

    /// All the apis that wgpu offers first tier of support for.
    Primary = Self::Vulkan | Self::Metal | Self::Dx12 | Self::BrowserWebgpu,
    /// All the apis that wgpu offers second tier of support for. These may
    /// be unsupported/still experimental.
    Secondary = Self::Gl,
    /// Apis that are quick to debug / setup for a fast iteration cycle
    Debug = Self::Gl,
}

impl From<GpuBackend> for wgpu::Backends {
    fn from(value: GpuBackend) -> Self {
        use wgpu::Backends as B;
        match value {
            GpuBackend::Noop => B::NOOP,
            GpuBackend::Vulkan => B::VULKAN,
            GpuBackend::Gl => B::GL,
            GpuBackend::Metal => B::METAL,
            GpuBackend::Dx12 => B::DX12,
            GpuBackend::BrowserWebgpu => B::BROWSER_WEBGPU,
        }
    }
}
impl From<GpuBackendFlags> for wgpu::Backends {
    fn from(backends: GpuBackendFlags) -> Self {
        let mut flags = wgpu::Backends::empty();
        for backend in backends {
            flags |= backend.into();
        }
        flags
    }
}

#[derive(Clone, PartialEq)]
pub struct GpuParam {
    pub instance: GpuInstanceDescriptor,
    pub lib_wgpu_instance: WgpuInstanceDescriptor,
    pub power_preference: GpuPowerPreference,
    //pub compatible_surface: Option<wgpu::SurfaceTarget<'static>>,
    /// Locks the graphics once for the whole draw of a frame, instead of once for each draw call. `true` by default.
    ///
    /// The other threads that need to draw then need to wait for the end of the frame.
    pub lock_draw: bool,
    /// How many frames the cpu can prepare before the screen shows them. `1` by default: what the screen shows is the most
    /// recent (a dragged window follows the cursor closely). `2` (the default of wgpu) lets the cpu prepare the next frame while
    /// the gpu draws the current one: smoother when the frames are heavy, but one frame late.
    pub frame_latency: u32,
}
impl Default for GpuParam {
    fn default() -> Self {
        Self {
            instance: Default::default(),
            lib_wgpu_instance: Default::default(),
            power_preference: Default::default(),
            lock_draw: true,
            frame_latency: 1,
        }
    }
}
impl Debug for GpuParam {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuParam")
            .field("instance", &self.instance)
            .field("power_preference", &self.power_preference)
            .field("lock_draw", &self.lock_draw)
            .field("frame_latency", &self.frame_latency)
            .finish()
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(rename_all = "snake_case"))]
pub enum GpuPowerPreference {
    #[default]
    /// Power usage is not considered when choosing an adapter.
    None = 0,
    /// Adapter that uses the least possible power. This is often an integrated GPU.
    LowPower = 1,
    /// Adapter that has the highest performance. This is often a discrete GPU.
    HighPerformance = 2,
}
impl From<GpuPowerPreference> for wgpu::PowerPreference {
    fn from(val: GpuPowerPreference) -> Self {
        match val {
            GpuPowerPreference::None => wgpu::PowerPreference::None,
            GpuPowerPreference::LowPower => wgpu::PowerPreference::LowPower,
            GpuPowerPreference::HighPerformance => wgpu::PowerPreference::HighPerformance,
        }
    }
}
