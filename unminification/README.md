# Unminification

This is an [SWC](https://swc.rs/) plugin which aims to reverse many of the effects of code minification.

## Setup

- use Rust nightly: `rustup override set nightly`
- run: `rustup target add wasm32-wasi`
- build using: `cargo build-wasi --release`