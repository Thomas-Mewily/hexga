//! Vignette with editable center, radius, waveform boundary and hollow/reverse mode.
//! Run with `cargo run -p hexga_engine --example vignette`.
#[path = "../shared/effect_lab.rs"]
mod effect_lab;
#[hexga_engine::main]
async fn main() { effect_lab::run(8).await; }
