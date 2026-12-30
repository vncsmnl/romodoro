# Getting started

## Install

Download the package for your system and follow the [README](../README.md#download).

### Linux tar.gz

For distributions without a `.deb` or `.rpm`, use the `tar.gz` from the [releases page](https://github.com/vncsmnl/romodoro/releases/latest). It needs glibc 2.35 or later, fontconfig and libxkbcommon. On X11, it also needs libxkbcommon-x11, libX11, libX11-xcb, libxcb, libXcursor and libXi.

Notifications use `notify-send`; sound uses `canberra-gtk-play` or `paplay`.

## First use

1. Open Romodoro. The first time, it shows the clock; after that, the last mode you used.
2. Go to the Pomodoro (`3` or `Ctrl+3`).
3. Press `Space` to start the 25-minute focus.
4. Press `Ctrl+T` to keep the window always on top (no effect on Wayland), or `Ctrl+M` to shrink it to the pill.

## Run from source

You need Rust 1.95 or later, with the MSVC toolchain on Windows or the Xcode command line tools on macOS. On Debian and Ubuntu, install these first:

```bash
sudo apt-get install pkg-config libfontconfig-dev libxkbcommon-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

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
