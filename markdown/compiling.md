rustup set default-host wasm32-unknown-unknown
rustup set default-host x86_64-pc-windows-msvc

https://sotrh.github.io/learn-wgpu/beginner/tutorial1-window/#wasm-pack

wasm-pack build

wasm-pack build --target web



On linux:


```bash
# to use the `gamepad` feature (or disable it)
sudo apt-get install libudev-dev
```