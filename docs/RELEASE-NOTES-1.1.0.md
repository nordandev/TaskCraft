<!-- Made by Nordan -->
# TaskCraft 1.1.0

## Sessions and playback

Recording, playback, Auto clicker and MIDI pad sessions update the window as soon as they finish.

The Stop shortcut and Stop button work during the short pause between repeated playback passes.

## Files and interface

File dialogs and disk reads or writes for macros and MIDI sets run in the background. TaskCraft shows an opening or saving status and disables other controls until the file task ends.

Closing the app while opening or saving waits for it to finish. If a save fails, the window stays open with your unsaved recording.

The recorder timeline reuses its bars until the macro changes. While the MIDI panel is open, TaskCraft skips building the recorder view.

## Macro imports

AutoHotkey and Jitbit imports make fewer temporary memory allocations when reading commands and repeated key or mouse actions.

## Windows and Linux

On Windows, uninstalling removes the empty install folder even when TaskCraft stays open with an unsaved recording.

On Wayland, TaskCraft skips unrelated input devices when setting up shortcuts and does not wait in the UI for previous shortcut listeners to close. Playback, Auto clicker and MIDI pads reuse the virtual keyboard and mouse when possible.

On X11, consecutive pointer moves in one read share a single position check and keep their order relative to keys and mouse buttons.

## Updating

If you use 0.3.0 or 1.0.0 with Auto-update on, open TaskCraft to check for the update. Save your changes so the update can finish. On earlier versions, install 1.1.0 manually.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
