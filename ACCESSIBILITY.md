<!-- Made by Nordan -->
# TaskCraft accessibility

TaskCraft runs on Windows and Linux with X11 or Wayland. Our goal is to let people record, play and stop macros without a mouse. The interface is in English.

## Keyboard navigation

- Press `Tab` to move to the next available control or `Shift+Tab` to go back. A ring shows which control has focus.
- Press `Enter` or `Space` to activate the focused button.
- In Settings, focus the theme switch and press the left arrow for Dark or the right arrow for Light. Choose Save to keep the change.
- In Auto clicker, focus the Speed slider and use the left or right arrow to change the rate by one repeat per second.

By default, `F8` starts recording, `F9` starts playback and `F6` starts or stops Auto clicker. Press `F10` to stop any of them. If a shortcut conflicts with your assistive software, open Settings, focus the shortcut, press `Enter` and type a new key combination. Choose Save. See the [shortcut list](README.md#shortcuts) for available keys.

## Sound cues

In Settings, turn on Sounds and choose Save. TaskCraft plays a cue when recording or playback starts or ends. A different cue signals a cancelled countdown or early stop. Sounds are off by default. Auto clicker and MIDI pads stay silent.

## Known limitations

On Wayland, the active app may also receive TaskCraft shortcuts. Choose keys that the active app leaves unused. Global keyboard shortcuts need permission to read the keyboard device. See [Wayland and Hyprland](README.md#wayland-and-hyprland) for details.

Screen reader compatibility is unverified.

## Report an accessibility barrier

[Report a problem on GitHub](https://github.com/nordandev/TaskCraft/issues/new?template=bug_report.yml). Describe which control you tried to use, what you expected and what happened. If you use assistive software, include its name and version if you know them.

You can describe the problem without sharing a recording. If you include a sample, use test input only. Both `.taskcraft` and `.taskpads` files store keystrokes in plain text.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](README.md#current-support).
