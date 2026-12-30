<!-- wikikit:front-door:start -->

<h1 align="center">
  <img src="packaging/icons/romodoro.png" width="128" alt=""><br>
  Romodoro
</h1>

<p align="center">A clock, a stopwatch and a Pomodoro timer in one small window.</p>

<div align="center">

[![Windows](https://img.shields.io/badge/Windows-0078D4?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTEgMWgxMC41djEwLjVIMXpNMTIuNSAxSDIzdjEwLjVIMTIuNXpNMSAxMi41aDEwLjVWMjNIMXpNMTIuNSAxMi41SDIzVjIzSDEyLjV6Ii8%2BPC9zdmc%2B&logoColor=fff&style=flat)](#windows)
[![macOS](https://img.shields.io/badge/macOS-000?logo=apple&logoColor=fff&style=flat)](#macos)
[![Ubuntu](https://img.shields.io/badge/Ubuntu-E95420?logo=ubuntu&logoColor=fff&style=flat)](#linux)
[![Debian](https://img.shields.io/badge/Debian-A81D33?logo=debian&logoColor=fff&style=flat)](#linux)
[![Fedora](https://img.shields.io/badge/Fedora-51A2DA?logo=fedora&logoColor=fff&style=flat)](#linux)
[![openSUSE](https://img.shields.io/badge/openSUSE-73BA25?logo=opensuse&logoColor=fff&style=flat)](#linux)
[![Made with Rust](https://img.shields.io/badge/Rust-000?logo=rust&logoColor=fff&style=flat)](https://www.rust-lang.org/)
[![Made with Slint](https://img.shields.io/badge/Slint-2379F4?logo=slint&logoColor=fff&style=flat)](https://slint.dev/)
[![Latest version](https://img.shields.io/github/v/release/vncsmnl/romodoro?label=version&color=FF6961&style=flat)](https://github.com/vncsmnl/romodoro/releases/latest)
[![MIT license](https://img.shields.io/github/license/vncsmnl/romodoro?color=555&style=flat)](LICENSE)

</div>

<p align="center"><img src="docs/images/screens.png" alt="The three Romodoro screens: clock, Pomodoro and stopwatch"></p>

Romodoro helps you focus: work for 25 minutes, rest for 5, and let the app tell you when to switch. It is free, works offline and needs no account.

**[Download](#download)** · [Features](#features) · [Shortcuts](#shortcuts) · [User guide](docs/how-to/use-timers.md)

## Download

Click the button for your computer. The download is about 6 MB or less.

### Windows

[![Download for Windows](https://img.shields.io/badge/Download_for_Windows-0078D4?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTEgMWgxMC41djEwLjVIMXpNMTIuNSAxSDIzdjEwLjVIMTIuNXpNMSAxMi41aDEwLjVWMjNIMXpNMTIuNSAxMi41SDIzVjIzSDEyLjV6Ii8%2BPC9zdmc%2B&logoColor=fff&style=for-the-badge)](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-win-x64-setup.exe)

1. Open the downloaded file.
2. If you see "Windows protected your PC", click **More info**, then **Run anyway**.
3. Click **Yes** when Windows asks for permission, and follow the installer.

Works on Windows 10 (version 1809) and later. For less common computers, there is a version for [32-bit Windows](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-win-x86-setup.exe) and one for [Windows on ARM](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-win-arm64-setup.exe).

### macOS

[![Download for Mac with Apple chip](https://img.shields.io/badge/Mac_with_Apple_chip-000?logo=apple&logoColor=fff&style=for-the-badge)](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-macos-arm64.dmg)
[![Download for Mac with Intel chip](https://img.shields.io/badge/Mac_with_Intel_chip-555?logo=apple&logoColor=fff&style=for-the-badge)](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-macos-x64.dmg)

Not sure which one? Open the Apple menu and click **About This Mac**. If the chip is an Apple M1, M2 or another M, choose Apple.

1. Open the downloaded file and drag Romodoro to **Applications**.
2. Open Romodoro. The first time, macOS blocks it.
3. Go to **System Settings > Privacy & Security** and click **Open Anyway**.

Works on macOS 11 and later.

### Linux

[![Download for Ubuntu and Debian](https://img.shields.io/badge/Ubuntu_and_Debian-E95420?logo=ubuntu&logoColor=fff&style=for-the-badge)](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-linux-x64.deb)
[![Download for Fedora and openSUSE](https://img.shields.io/badge/Fedora_and_openSUSE-51A2DA?logo=fedora&logoColor=fff&style=for-the-badge)](https://github.com/vncsmnl/romodoro/releases/latest/download/Romodoro-linux-x64.rpm)

Open a terminal in the folder with the downloaded file and run the command for your system:

```bash
sudo apt install ./Romodoro-linux-x64.deb                          # Ubuntu, Debian
sudo dnf install ./Romodoro-linux-x64.rpm                          # Fedora
sudo zypper install --allow-unsigned-rpm ./Romodoro-linux-x64.rpm  # openSUSE
```

Works on Ubuntu 22.04, Debian 12, openSUSE Leap 16 and later, and on Fedora. For ARM computers and other distributions, see [all files](https://github.com/vncsmnl/romodoro/releases/latest) and the [Linux notes](docs/getting-started.md#linux-targz).

<details>
<summary>Why does my computer show a warning?</summary>

Windows and macOS warn about apps that do not have a paid certificate from the developer, and Romodoro does not have one. The code is open, and every file on the [releases page](https://github.com/vncsmnl/romodoro/releases/latest) has a SHA-256 checksum if you want to check your download.

</details>

## Features

- **Pomodoro:** 25 minutes of focus, then a 5-minute break. After four rounds, the break is 15 minutes. A sound and a notification tell you when each stage ends, and the next one starts on its own.
- **Stopwatch:** record laps and compare their times.
- **Clock:** the time and the date, easy to read.
- **Always on top:** click the pin to keep Romodoro above your other windows. This does not work in Wayland sessions on Linux.
- **Mini mode:** shrink the window to a small pill that shows only the time. Double-click the pill to go back.

  <img src="docs/images/pill.png" width="176" alt="Romodoro in mini mode, with 18:58 left">

- **English and Portuguese:** the app follows the language of your system.

## Shortcuts

You can do everything with the mouse. If you prefer the keyboard:

| Key | What it does |
|---|---|
| `Space` | Start or pause |
| `R` | Reset |
| `L` | Record a lap |
| `S` | Skip to the next Pomodoro stage |
| `1`, `2`, `3` | Clock, stopwatch, Pomodoro |
| `Ctrl+M` | Mini mode |
| `Ctrl+T` | Always on top |
| `Esc` | Close a notice or leave mini mode |

On a Mac, use `Command` instead of `Ctrl`.

## Help

Found a problem or have an idea? [Open an issue](https://github.com/vncsmnl/romodoro/issues).

Want to build or change the app? Start with [Run from source](docs/getting-started.md#run-from-source) and the [documentation](docs/index.md).

<!-- wikikit:front-door:end -->

## License

[MIT](LICENSE). The interface uses [Slint](https://slint.dev) under `LicenseRef-Slint-Royalty-free-2.0` and the Inter font under the [SIL Open Font License](assets/fonts/OFL.txt).

<a href="https://slint.dev"><img src="docs/images/made-with-slint.png" alt="Made with Slint" width="160"></a>
