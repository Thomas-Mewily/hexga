//! A gpu for the tests: the noop backend, which does nothing (the pixels can't be read back).
use super::*;
use std::future::Future;
use std::pin::pin;
use std::sync::Once;
use std::task::{Context, Poll, Waker};

/// Initializes the gpu singleton with the noop backend, once for every test.
pub fn init_noop_gpu() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::NOOP,
            backend_options: wgpu::BackendOptions { noop: wgpu::NoopBackendOptions { enable: true }, ..Default::default() },
            ..Default::default()
        });
        // The noop backend resolves both requests immediately.
        let context = &mut Context::from_waker(Waker::noop());
        let Poll::Ready(Ok(adapter)) = pin!(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).poll(context) else {
            panic!("Could not initialize the noop adapter");
        };
        let descriptor = wgpu::DeviceDescriptor { required_features: TextureFormat::optional_features(&adapter), ..Default::default() };
        let Poll::Ready(Ok((device, queue))) = pin!(adapter.request_device(&descriptor)).poll(context) else {
            panic!("Could not initialize the noop device");
        };
        assert!(GPU.init(GpuContext::from_wgpu(instance, adapter, device, queue)).is_ok());
    });
}
