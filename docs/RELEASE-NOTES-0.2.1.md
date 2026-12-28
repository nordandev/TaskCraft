<!-- Made by Nordan -->
# TaskCraft 0.2.1

Open Settings and click the button next to Capture to choose Both, Keyboard or Mouse. Click Save. Keyboard mode ignores mouse input. Mouse mode ignores keystrokes except the Stop shortcut.

Auto trim is off by default. Turn it on to remove the pauses before the first recorded event and after the last one. Pauses between events and the time you hold a key or button stay in the recording. Both options apply to new recordings only.

## Settings and sounds

The theme switch is at the top of Settings. Auto trim, Record delay, Playback delay, Update checks and Sounds each have their own switch.

Sounds are off by default. Turn on Sounds and click Save to hear a short cue when recording or playback starts or finishes. A fifth cue plays if you cancel a countdown or stop playback early. All five sounds work offline. MIDI pads stay silent.

## Mouse playback on KDE Plasma

On Wayland, TaskCraft now uses a temporary KWin script over the local session bus to read the cursor position when you record the mouse. Playback uses those positions directly, so TaskCraft leaves your system acceleration settings alone. Keyboard mode skips this step. See the [privacy policy](https://github.com/nordandev/TaskCraft/blob/0.2.1/PRIVACY.md) for details.

Older macros still open. If a relative recording misses its target, record it again with 0.2.1. Use the same monitor layout and scaling for playback.

## Other fixes

On Windows, TaskCraft now records keystrokes while its own window has focus.

Reset defaults keeps your choice for update checks. If TaskCraft cannot read your preferences file, it skips the startup check.

TaskCraft checks that macro, pad set and settings files are regular files within their size limits before reading them. AutoHotkey imports reject oversized repeats before expanding them and avoid a duplicate Shift press for shifted punctuation.

On Windows, an unreadable user profile no longer stops the uninstaller from clearing preferences in other profiles.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
