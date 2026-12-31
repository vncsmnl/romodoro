# Changelog

All notable changes to Romodoro are documented here. Release notes are generated from the version heading that matches the Git tag.

## [1.2.1] - 2026-12-31

### Fixed

- On Linux with Wayland (the default in GNOME), the window no longer has black tips around its rounded corners, and the pill no longer shows a black rectangle behind it.

## [1.2.0] - 2026-12-30

### Added

- English interface. The app follows the preferred languages of the system: the first of English or Portuguese in the list, or English if neither is there. This includes the date and the notifications.

### Changed

- The documentation, the code comments and the build messages are in English.

## [1.1.0] - 2026-12-30

### Added

- Linux packages in `.deb` (Debian 12, Ubuntu 22.04 or later) and `.rpm` (Fedora, openSUSE Leap 16 or later) for x64 and arm64. They install the dependencies, the menu entry and the icon.
- macOS disk images (`.dmg`) for Intel and Apple Silicon.

The `tar.gz` archives are still available for both systems.

### Fixed

- The README now lists every library the Linux `tar.gz` needs.

## [1.0.0] - 2026-12-30

### Changed

- Rewrote the application in Rust with Slint, replacing .NET and Avalonia. No runtime needs to be installed.
- Windows installers are built per architecture, no longer download the .NET runtime, and remove the files left by 0.3.0 and 0.4.0.
- Linux and macOS packages are `tar.gz` archives that keep the executable bit; macOS ships as `Romodoro.app`, and its download is renamed from `Romodoro-osx-*.zip` to `Romodoro-macos-*.tar.gz` (Linux changes from `.zip` to `.tar.gz`).
- WinGet manifests drop the .NET dependency, add a minimum Windows version and Apps and Features entries, and include English and Brazilian Portuguese descriptions.
- All three modes share one window size (320×420, minimum 300×400); Pomodoro no longer opens a taller window.
- "Always on top" moved from the footer checkbox to a pin button in the header. It has no effect on Wayland.
- Laps are recorded only while the stopwatch is running, and are listed newest first with their number and difference.
- The app opens in the last used mode instead of always opening on the clock.

### Added

- MIT license, included in every package.
- Keyboard shortcuts for every main action, including `1`, `2` and `3`, with or without `Ctrl`, to switch modes.
- Pill and pin buttons in the header.
- Reduced-motion system setting is honored on Windows, macOS and GNOME.
- The last mode and the always-on-top choice are remembered.
- Completion sound on Linux and macOS.

### Fixed

- "Skip" now advances the Pomodoro stage and does not count a skipped focus as completed.
- The Pomodoro keeps running and notifying on every tab and in pill mode.
- After the computer sleeps, only the expired stage completes, on Windows, Linux and macOS. If it is up to 60 s late, the next stage runs on its own, counted from the end of the previous one; beyond that it waits, full and paused.
- Notifications on Windows no longer use `msg`, and an in-app banner appears when a notification fails.
- The progress ring stays visible at 100%, the countdown only shows `00:00` when it has finished, and the stopwatch no longer wraps after 24 hours.
- The window size survives switching tabs and using pill mode.

## [0.4.0] - 2026-09-26

### Added

- Compact pill mode for the active timer, with double-click toggling and animated window resizing.
- Seconds in the clock display.

## [0.3.0] - 2026-09-19

### Changed

- Migrated the application and Windows packaging to .NET 10 with a framework-dependent installer and WinGet manifest generation.

## [0.2.0] - 2026-09-19

### Added

- Custom title bar with accessible minimize and close controls.
- Mouse resizing from every window edge and corner.
- New Romodoro application icon and title-bar branding.

### Changed

- Responsive layouts for the clock, stopwatch, and Pomodoro modes, including a compact `320x420` minimum window size.
- Scrollable stopwatch laps and proportionally scaling timer controls for smaller windows.
- Built-in vector icons replace the external Material Icons dependency.

### Fixed

- Removed the shadow artifact around the rounded lower corners.
- Corrected mode-icon alignment and scaling.
- Made clock formatting independent of the operating system time zone.
- Normalized C# whitespace so formatting checks pass consistently on Linux CI runners.

## [0.1.0] - 2026-09-18

### Added

- Avalonia desktop application for Windows, macOS, and Linux.
- Clock mode with localized Portuguese date and time.
- Stopwatch mode with pause, resume, reset, and laps.
- Standard Pomodoro cycle with 25-minute focus, 5-minute short break, and 15-minute long break after four focuses.
- Cross-platform completion notification and sound fallback.
- Figma-based dark floating interface with always-on-top control.
- Automated tests for clock, stopwatch, Pomodoro transitions, and notification fallback.
- CI/CD workflows for static analysis, tests, multi-runtime publishing, checksums, and GitHub Releases.
