# Getting started

## Install

Download the package for your system and follow the [README](../README.md#download).

## First use

1. Open Romodoro. The first time, it shows the clock; after that, the last mode you used.
2. Go to the Pomodoro (`3` or `Ctrl+3`).
3. Press `Space` to start the 25-minute focus.
4. Press `Ctrl+T` to keep the window always on top (no effect on Wayland), or `Ctrl+M` to shrink it to the pill.

## Run from source

You need Rust 1.95 or later. On Linux, also install the [system dependencies](../README.md#build).

```bash
cargo run
```

## Check before you push

The same steps as the CI:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The packaging and release tests use PowerShell 7:

```powershell
./build/Invoke-Tests.ps1
```
