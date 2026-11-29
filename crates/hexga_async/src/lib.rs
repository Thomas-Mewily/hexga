#![doc = include_str!("../README.md")]
use hexga_core::asynchrone::WasmSend;

pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    pub use super::AsyncSpawn;
}

pub trait AsyncSpawn
where
    Self: Future<Output = ()> + WasmSend + 'static,
{
    fn spawn(self);
}

impl<F> AsyncSpawn for F
where
    F: Future<Output = ()> + WasmSend + 'static,
{
    fn spawn(self) {
        #[cfg(not(target_arch = "wasm32"))]
        smol::spawn(self).detach();
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(self);
    }
}
