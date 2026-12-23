//! Interactive glass controls: shared fields, waveforms and shader clipping.
//! Use the sliders in the scrolling panel; "Next effect" explores the other materials.
//! Run with `cargo run -p hexga_engine --example glass`.
#[path = "../shared/effect_lab.rs"]
mod effect_lab;
#[hexga_engine::main]
async fn main() { effect_lab::run(3).await; }
