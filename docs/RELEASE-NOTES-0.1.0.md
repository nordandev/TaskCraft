<!-- Made by Nordan -->
TaskCraft records mouse and keyboard actions on Windows and Linux. It runs offline and collects no telemetry.

Press F8 in TaskCraft to record. Press F10 to stop, switch to your target window and press F9 to play the macro. You can change the speed, repeat a recording or assign different macros to MIDI pads. A pad starts playback immediately.

## Downloads

| Platform | File |
| --- | --- |
| Windows x64 | Extract `TaskCraft-0.1.0-windows-x64.zip` and run `taskcraft.exe`. |
| Linux x86_64 | Make `TaskCraft-0.1.0-linux-x86_64.AppImage` executable and run it. |
| Linux x86_64 without FUSE | Extract `TaskCraft-0.1.0-linux-x86_64.tar.gz` and run `./taskcraft`. |

See the [installation instructions](https://github.com/nordandev/TaskCraft/blob/0.1.0/README.md#installation) for system libraries and per-user installation. Wayland and Hyprland need access to input devices and `/dev/uinput`.

## Importing macros

Open a TinyTask `.rec` file, a simple AutoHotkey `.ahk` script or a text-based Jitbit `.mcr` file with Ctrl+O. Save a copy as `.taskcraft` with Ctrl+S. TaskCraft reads a [subset of macro commands](https://github.com/nordandev/TaskCraft/blob/0.1.0/README.md#importing-macros). Use Windows or X11 for imports with screen coordinates.

Only play macros you trust. Recordings and MIDI sets store keystrokes in plain text.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
