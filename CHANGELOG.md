<!-- Made by Nordan -->
# Changelog

## 1.2.0 - 2026-12-28

- On Windows, tapping F10 quickly to stop recording no longer leaves the Stop key in the macro and blocks playback.
- TaskCraft saves macros and MIDI sets without keeping a second copy of the full JSON file in memory.
- Toolbar icons now store only their opacity. TaskCraft applies the same light and dark colors as before.
- On Wayland, the recorder reads up to eight batches of input per device in each cycle to keep up with fast mouse movement.
- On X11, playback sends each scroll press and release together before it waits for the server.

## 1.1.1 - 2026-12-28

You can now [verify the OpenPGP signature](docs/signing.md#verify-a-download) of the Linux AppImage or `.tar.gz` archive before you run or extract it. TaskCraft's features and automatic updates work as in 1.1.0.

## 1.1.0 - 2026-12-25

- Recording, playback, Auto clicker and MIDI pad sessions update the window as soon as they finish.
- Stop works during the short pause between repeated playback passes.
- File dialogs and disk reads or writes for macros and MIDI sets run in the background. TaskCraft shows status and disables other controls until the operation ends, and keeps the window open with your unsaved recording if a save fails.
- The recorder timeline reuses its bars until the macro changes, and the MIDI panel skips building the recorder view.
- AutoHotkey and Jitbit imports make fewer temporary memory allocations when reading commands and repeated actions.
- On Wayland, TaskCraft skips unrelated input devices when setting up shortcuts and does not wait in the UI for previous shortcut listeners to close. Playback, Auto clicker and MIDI pads reuse the virtual keyboard and mouse when possible.
- On X11, consecutive pointer moves in one read share a single position check and keep their order relative to keys and mouse buttons.
- On Windows, uninstalling removes the empty install folder even when TaskCraft stays open with an unsaved recording.

See the [1.1.0 release notes](docs/RELEASE-NOTES-1.1.0.md) for details.

## 1.0.0 - 2026-12-21

- Press F6 to repeat a mouse button or a key. Auto clicker runs at 1 to 100 repeats per second. Double sends two presses per repeat. You can set a repeat count, choose a start delay or run until you press F6 or F10.
- You can assign Auto clicker to a keyboard shortcut, the middle mouse button or either side button.
- Auto trim is on by default for new installations. TaskCraft keeps your saved choice.
- Playback starts without a countdown. Record delay still gives you three seconds before recording.
- Settings now shows the version number and puts the theme switch next to Capture. You can change Record, Play, Stop and Auto clicker. Open (Ctrl+O), Save (Ctrl+S) and Back (Esc) have fixed shortcuts.
- The MIDI panel opens while TaskCraft scans for inputs in the background. Use the back arrow or Esc to leave MIDI or Auto clicker.
- Windows now gets a separate 64-pixel taskbar icon. On Linux, TaskCraft uses a larger window icon on X11 and identifies its desktop launcher on Wayland.

## 0.3.0 - 2026-12-20

- Click the eraser next to Save to clear the current macro. TaskCraft asks before discarding an unsaved recording. Saved files and MIDI pad assignments stay unchanged.
- Auto-update replaces Update checks in Settings and uses the existing `check_updates` preference, which stays on by default.
- TaskCraft downloads the package matching your installation, checks its size and SHA-256 hash against GitHub's release metadata, waits until recording and playback are idle and all changes are saved, installs the update and restarts.
- Users on 0.2.1 need to upgrade to 0.3.0 manually once to get automatic updates for later releases.
- Windows Setup and MSI installers record the executable path and installer type in `HKLM\Software\Nordan.TaskCraft` so the updater picks the matching package.
- Click Retry in the header if the download or verification fails.

See the [0.3.0 release notes](docs/RELEASE-NOTES-0.3.0.md) for details.

## 0.2.1 - 2026-12-20

In Settings, choose whether to record the keyboard, mouse or both. Auto trim can remove pauses at the start and end of new recordings.

- Optional sound cues signal the start and end of recording and playback. A separate cue signals cancellation. Sounds are off by default and MIDI pads stay silent.
- Settings now has switches for Auto trim, Record delay, Playback delay, Update checks and Sounds. The theme switch is at the top.
- On Windows, TaskCraft now records keystrokes while its own window has focus.
- On KDE Plasma with Wayland, mouse recording reads the cursor position from KWin after pointer acceleration.
- Reset defaults keeps your update preference. An unreadable settings file no longer turns update checks back on.
- TaskCraft checks that opened files are regular files within their size limits before allocating space.
- AutoHotkey imports reject oversized repeats before expanding them and avoid a duplicate Shift press for shifted punctuation.
- Windows uninstall continues clearing preferences in other profiles if it cannot read one profile.

See the [0.2.1 release notes](docs/RELEASE-NOTES-0.2.1.md) for details.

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

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](README.md#current-support).
