# Setup

## Prerequisites

- Rust stable toolchain (`rustup`, `cargo`)
- C compiler toolchain (`clang`, `llvm`) for fuzz engines
- Linux recommended

## Install fuzzing tools

```bash
rustup toolchain install nightly
cargo install cargo-fuzz
cargo install cargo-afl
cargo install honggfuzz
```

## Verify installs

```bash
cargo fuzz --help
cargo afl --help
cargo hfuzz --help
```

## Prepare output directories

All required directories are created automatically by the scripts in `scripts/fuzz`.
