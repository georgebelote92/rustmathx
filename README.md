# RustMathX

A lightweight, efficient, and easy-to-use mathematical utility library for Rust.

## Features

- Basic arithmetic operations
- Safe division with zero-denominator handling
- No external dependencies
- Cross-platform support
- Simple and intuitive API

## Installation

```bash
cargo add rustmathx
```

Alternatively, add this to your Cargo.toml:

```toml
[dependencies]
rustmathx = "0.1.0"
```

## Usage

```rust
use rustmathx::{add, subtract, multiply, divide};

fn main() {
    println!("{}", add(10.0, 20.0));
    println!("{}", subtract(20.0, 10.0));
    println!("{}", multiply(5.0, 4.0));
    println!("{:?}", divide(20.0, 4.0));
}
```

## Development

```bash
cargo build
cargo test
```

## License

This project is licensed under the MIT License.
