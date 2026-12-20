<!-- Made by Nordan -->
# Changelog

## 0.2.0 - 2026-12-20

F8 now starts recording from any window. TaskCraft ignores keys you were holding when recording started.

- Recording and playback start immediately by default. Each has its own optional three-second countdown in Settings.
- The Dark and Light buttons are now a single switch. You can click it, drag it or use the Left and Right arrow keys.
- TaskCraft checks GitHub for updates at startup and shows a link when a newer version is available. You can turn off the check in Settings.
- Setup and MSI now install TaskCraft in `Program Files` for all Windows users. Each account keeps its own settings.

See the [0.2.0 release notes](docs/RELEASE-NOTES-0.2.0.md) for details.

## 0.1.1 - 2026-12-19

Open Settings from the gear icon to change the theme or reassign Record, Play, Stop, Open, Save and Back. TaskCraft remembers your choices.

- Use your own Play and Stop shortcuts from another window. Settings warns you if a shortcut is already assigned.
- Toolbar tips show the action name. Tab and Shift+Tab show the focus ring. Clicking hides it.
- Install TaskCraft on Windows x64 or ARM64 with Setup or MSI, or run the portable EXE. Both installers add a Start menu shortcut and a Windows Settings entry for your account.
- Uninstalling clears preferences and keeps your saved macros and MIDI sets.

See the [0.1.1 release notes](docs/RELEASE-NOTES-0.1.1.md) for details.

## 0.1.0 - 2026-12-19

TaskCraft records mouse movements, clicks, scrolling and keystrokes on Windows, X11 and Wayland.

- Play a macro at 25% to 800% speed. Repeat it a fixed number of times or loop until you press F10.
- Assign macros to MIDI notes and momentary Control Change buttons. Save a set as a `.taskpads` file.
- Open TinyTask recordings and simple AutoHotkey or Jitbit macros. Save converted macros as `.taskcraft` files.
- Choose a light or dark theme. TaskCraft runs offline and collects no telemetry.
- Run a portable copy or install TaskCraft for your account.

See the [0.1.0 release notes](docs/RELEASE-NOTES-0.1.0.md) for details.
