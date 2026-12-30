# User guide

The interface is in Brazilian Portuguese. This guide gives the on-screen name of a control in parentheses where it helps.

## Window

The three tabs at the top switch the mode: clock (**Relógio**), stopwatch (**Cronômetro**) and **Pomodoro**. Clicking the active tab does nothing. You can drag the window by any part of the header.

The pill button (**Modo pílula**), or a double-click on the header, shrinks the window. A double-click on the pill restores the previous size. The pin button (**Sempre no topo**) turns "always on top" on and off.

On Wayland, the system does not let the app put itself always on top (winit 0.30 ignores the request), so the option has no effect. It works in X11 sessions.

With "reduce motion" turned on in the system (Windows, macOS, or GNOME on Linux), the interface does not animate; only the soft color change on hover remains. On macOS and Linux, if you change the setting while the app is open, it takes effect after the next tab or pill switch.

You can resize the window (minimum 300 × 400). It keeps its size when you switch tabs and when you leave the pill.

## Clock

Shows the local time in 24-hour format and the date in Portuguese, for example `quarta-feira, 30 de dezembro`.

## Stopwatch

`Space` starts or pauses, `L` records a lap (only while the stopwatch is running), and `R` clears the time and the laps. Laps are listed newest first, with their number, total and difference. The hours keep counting past 24.

## Pomodoro

`Space` starts or pauses. The cycle is 25 minutes of focus and a 5-minute short break; after 4 completed focuses there is a 15-minute long break.

- At the end of each stage there is a notification and a sound, and the next stage starts on its own. If the notification fails, a notice appears in the window.
- **Skip** (**Pular etapa**, `S`) goes to the next stage without a notification. A skipped focus does not count as completed and leads to a short break.
- **Reset** (**Reiniciar etapa**, `R`) returns the current stage to its full time and pauses it.
- The Pomodoro keeps running in any tab and in the pill.
- If the computer sleeps and the stage ended more than 1 minute ago, only that stage completes; the next one stays full and paused. This applies to Windows, Linux and macOS.
- The Pomodoro progress is not saved when you close the app.

## Shortcuts

On macOS, use `Command` instead of `Ctrl`.

| Key | Action |
|---|---|
| `Space` | Start or pause |
| `R` | Reset |
| `L` | Record a lap (while the stopwatch is running) |
| `S` | Skip the stage |
| `1`, `2`, `3` or `Ctrl+1`, `Ctrl+2`, `Ctrl+3` | Clock, stopwatch, Pomodoro |
| `Ctrl+M` | Pill mode |
| `Ctrl+T` | Always on top (no effect on Wayland) |
| `Esc` | Close the notice or leave the pill |
| `Tab` | Move through the controls |

When a button has the focus, `Space` or `Enter` activates only that button.

## Preferences

The app stores the last mode and the "always on top" option in `preferences.txt`:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\Romodoro` |
| macOS | `~/Library/Application Support/Romodoro` |
| Linux | `$XDG_CONFIG_HOME/romodoro` or, without that variable, `~/.config/romodoro` |

If the file is missing or corrupted, the defaults apply. To go back to them, close the app and delete the file.
