# 🦀 Rust + WebAssembly Image Filters

High-performance image processing in the browser using Rust and WebAssembly.
This project demonstrates how to manipulate pixel data directly from Rust, avoiding the performance overhead of JavaScript for heavy computations.

## 🚀 Features

- **Grayscale Filter**: Converts image to black & white using luminosity method.
- **Invert Filter**: Inverts RGB channels (negative effect).
- **Direct Memory Access**: Manipulates `Uint8Array` pixel buffers directly.

## 🛠️ Prerequisites

You need `wasm-pack` to build the project:
```bash
cargo install wasm-pack