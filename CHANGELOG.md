# Changelog

All notable changes to Romodoro are documented here. Release notes are generated from the version heading that matches the Git tag.

## [Unreleased]

### Changed

- Rewrote the application in Rust with Slint, replacing .NET and Avalonia. No runtime needs to be installed. This release is 0.5.0.
- Windows installers are built per architecture, no longer download the .NET runtime, and remove the files left by 0.3.0 and 0.4.0.
- Linux and macOS packages are `tar.gz` archives that keep the executable bit; macOS ships as `Romodoro.app`.
- WinGet manifests drop the .NET dependency, add a minimum Windows version and Apps and Features entries, and include English and Brazilian Portuguese descriptions.

### Added

- Keyboard shortcuts for every main action.
- The last mode and the always-on-top choice are remembered.
- Completion sound on Linux and macOS.

### Fixed

- "Skip" now advances the Pomodoro stage and does not count a skipped focus as completed.
- The Pomodoro keeps running and notifying on every tab and in pill mode.
- After the computer sleeps, only the expired stage completes and the next one waits, paused.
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
