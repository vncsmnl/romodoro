# Romodoro

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

## Stack

Rust 2024 with Slint (winit backend, software renderer), for the Windows, Linux and macOS desktops.

## Users

People who want to check the time, time their activities and organize focus sessions in a compact window that can stay on top of other applications.

## Product Purpose

Offer a clock, a stopwatch and a Pomodoro timer in one lightweight desktop application. The product succeeds when all three modes can be used continuously without taking the user out of the workflow.

## Operating Context

The application is a floating desktop window. The user switches between the three modes, controls timers, shrinks the window to a pill, and can keep it always visible on top of other applications.

## Capabilities and Constraints

- Clock and date updated in real time.
- Stopwatch with start, pause, reset and laps.
- Pomodoro with cycles of 25 minutes of focus, 5 minutes of short break, and 15 minutes of long break after four completed focuses.
- Automatic stage change; skipping a stage does not count as a completed focus.
- System notification and sound at the end of each stage, with a notice inside the app when the notification fails.
- Pill mode and an always-on-top toggle (no effect on Wayland, which does not let the app ask for it).
- After the computer sleeps, only the expired stage completes, on all three systems. If it is up to 60 s late, the next stage runs on its own, counted from the end of the previous one; beyond that, it stays full and paused.
- The last mode and always on top are kept between runs.
- English and Portuguese, following the language of the system.
- Small executable (up to 10 MB on Windows and 15 MB on Linux and macOS), with no runtime to install.
- When idle, the app redraws at most once per second.

## Brand Commitments

The Figma file “Tempo — Relógio, Cronômetro e Pomodoro” is the visual source of truth. The interface must preserve its compact composition, dark theme, coral accent (`#FF6661`) and Inter typeface. The Portuguese texts follow the file; the English ones are their translation.

## Evidence on Hand

Figma frames for the three modes:

- Clock: node `2:8`.
- Pomodoro: node `2:32`.
- Stopwatch: node `2:64`.

The previous version, in Avalonia (up to 0.4.0), is in the Git history.

## Product Principles

- Stay compact and readable while other applications are in use.
- Give immediate access to the essential actions of each mode.
- Preserve the state of the mode during normal interaction with the window.
- Behave consistently on the three operating systems.
- Use notifications and sound to announce completions without demanding constant attention.

## Accessibility & Inclusion

The controls must be reachable by keyboard, have accessible names and visible focus, keep a contrast compatible with the approved visual language, and respect the reduced-motion preference of Windows, macOS, and GNOME on Linux.
