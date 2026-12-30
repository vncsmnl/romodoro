# Romodoro

<!-- wikikit:front-door:start -->

A clock, stopwatch and Pomodoro timer in one compact window that can stay on top of the others. Written in Rust with Slint for Windows, Linux and macOS. The interface is in English or Portuguese, following the preferred languages of your system.

## Download

Get the latest version from the [releases page](https://github.com/vncsmnl/romodoro/releases/latest).

| System | File |
|---|---|
| Windows 10 (1809) or later | `Romodoro-win-x64-setup.exe`, `-x86-` or `-arm64-` |
| Debian 12, Ubuntu 22.04 or later | `Romodoro-linux-x64.deb` or `-arm64` |
| Fedora, openSUSE Leap 16 or later | `Romodoro-linux-x64.rpm` or `-arm64` |
| Other Linux (glibc 2.35 or later) | `Romodoro-linux-x64.tar.gz` or `-arm64` |
| macOS 11 or later | `Romodoro-macos-arm64.dmg` (Apple Silicon) or `-x64` (Intel) |

The packages are not signed by a trusted publisher, so your system may ask you to confirm:

- **Windows:** SmartScreen may show a warning when you run the installer.
- **macOS:** drag Romodoro to Applications and open it. Then allow it in System Settings > Privacy & Security > Open Anyway.
- **Linux:** install the file from the download folder:

  ```bash
  sudo apt install ./Romodoro-linux-x64.deb                          # Debian, Ubuntu
  sudo dnf install ./Romodoro-linux-x64.rpm                          # Fedora
  sudo zypper install --allow-unsigned-rpm ./Romodoro-linux-x64.rpm  # openSUSE
  ```

<details>
<summary>Libraries needed by the Linux <code>tar.gz</code></summary>

fontconfig and libxkbcommon. On X11, also libxkbcommon-x11, libX11, libX11-xcb, libxcb, libXcursor and libXi. Notifications use `notify-send`; sound uses `canberra-gtk-play` or `paplay`.

</details>

## Shortcuts

| Key | Action |
|---|---|
| `Space` | Start or pause |
| `R` | Reset |
| `L` | Record a lap |
| `S` | Skip the Pomodoro stage |
| `1`, `2`, `3` | Clock, stopwatch, Pomodoro |
| `Ctrl+M` | Pill mode |
| `Ctrl+T` | Always on top (no effect on Wayland) |
| `Esc` | Close the notice or leave pill mode |

On macOS, use `Command` instead of `Ctrl`.

## Build

You need Rust 1.95 or later, with the MSVC toolchain on Windows or the Xcode command line tools on macOS. On Debian and Ubuntu, install these first:

```bash
sudo apt-get install pkg-config libfontconfig-dev libxkbcommon-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

```bash
cargo run
cargo test
```

The [documentation](docs/index.md) covers usage, architecture and releases.

<!-- wikikit:front-door:end -->

## License

[MIT](LICENSE). The interface uses [Slint](https://slint.dev) under `LicenseRef-Slint-Royalty-free-2.0` and the Inter font under the [SIL Open Font License](assets/fonts/OFL.txt).

<a href="https://slint.dev"><img src="docs/images/made-with-slint.png" alt="Made with Slint" width="160"></a>
