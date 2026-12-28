<!-- Made by Nordan -->
# TaskCraft 0.2.0

You can start recording without switching back to TaskCraft. Press F8 in the window you want to record, F10 to stop and F9 to play it back.

## Recording and playback

Recording ignores keys you were holding when it started. If you had assigned a single letter to Record, TaskCraft picks an unused function key so typing that letter in another app cannot start a recording. You can change the shortcut in Settings.

Record and Play start immediately by default. Turn on Record delay or Playback delay for a three-second countdown. Press F10 to cancel it. MIDI pads still play immediately.

On Wayland, the active app can also receive these shortcuts. Pick keys that the app does not use.

## Settings

Click or drag the switch below Playback delay to choose Dark or Light. You can also use the Left and Right arrow keys. The switch skips the animation when you disable animation effects in Windows or turn off GNOME's `enable-animations` setting on Linux.

## Update checks

TaskCraft checks GitHub for a newer stable release at startup. When one is available, click Get in the main window to open the release page in your browser. TaskCraft never downloads updates automatically.

To turn off the check, open Settings, set Update checks to Off and click Save. GitHub sees your IP address and the request headers when a check runs. TaskCraft sends no macros or settings. The [privacy policy](../PRIVACY.md) lists the request details.

## Windows installers

Setup and MSI now install TaskCraft in `Program Files\TaskCraft` for all users. If you installed 0.1.0 or 0.1.1, remove it in Settings > Apps > Installed apps first. You can skip this step if you used the portable EXE.

All accounts share one Start menu shortcut. Each account keeps its own settings. Uninstalling removes preferences and keeps saved macros and MIDI sets.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
