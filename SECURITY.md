<!-- Made by Nordan -->
# Security policy

TaskCraft records keyboard and mouse input and replays it in the active window. On Wayland it reads devices under `/dev/input/` and writes to `/dev/uinput`. On KDE Plasma with Wayland it also loads a temporary KWin script over the local session bus during mouse recording. A bug in recording, playback or the file format can leak typed text or send input the user did not expect. Do not open a public issue for a vulnerability.

## Reporting a vulnerability

Report it privately with the "Report a vulnerability" button on the Security tab of the TaskCraft repository on GitHub.

If the Security tab has no such button, open an issue that only asks for a private way to send a report. Leave out every detail of the vulnerability and attach no files. Send the report once a private channel is agreed.

Include these facts.

- The TaskCraft version or commit.
- The Windows build number, or the Linux distribution with X11 or the Wayland compositor and its version.
- Steps to reproduce, or a proof of concept.
- What happened, and what should have happened.

If the report needs a `.taskcraft` file, record one with test text only. The file stores every keystroke in plain JSON. MIDI mappings also store keystrokes as plain text, so send them only with test keys.

## Versions

Report issues against the [latest release](https://github.com/nordandev/TaskCraft/releases/latest). Include a small example with dummy input if the issue involves a macro file.

## Scope

These count as vulnerabilities.

- A macro, MIDI pad set or imported file that reads or writes other files, crashes in a way an attacker can control, or makes TaskCraft do anything other than replay its stored actions.
- Recording that keeps capturing input after you use the Stop shortcut or button.
- Playback or Auto clicker that the configured Stop shortcut cannot stop.
- Keystrokes that end up anywhere other than memory or the file you save.

A macro that types commands or clicks buttons when you play it is expected behaviour. The README warns about this and says to play only files you trust.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](README.md#current-support).
