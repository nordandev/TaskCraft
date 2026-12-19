<!-- Made by Nordan -->
<p align="center">
  <img src="assets/Bielik.svg" alt="TaskCraft logo" width="128">
</p>

<h1 align="center">TaskCraft</h1>

<p align="center">
  A mouse and keyboard macro recorder for Windows and Linux (X11), written in Rust with Iced.
</p>

<p align="center">
  <a href="#what-it-does">What it does</a> ·
  <a href="#privacy-and-safety">Privacy and safety</a> ·
  <a href="https://github.com/nordandev/TaskCraft">TaskCraft on GitHub</a> ·
  <a href="https://windowcraft.dev">windowcraft.dev</a> ·
  <a href="https://github.com/nordandev/WindowCraft">WindowCraft on GitHub</a>
</p>

TaskCraft 0.1.0 is in development. The interface is in English. On Linux, TaskCraft requires an X11 session. Wayland is not supported yet.

## What it does

TaskCraft records mouse movements, clicks, scrolling and keystrokes. It keeps the pauses between actions. You can change the playback speed, choose how many times to repeat a macro or let it loop until you press `F10`.

| Key | Where it works | Action |
| --- | --- | --- |
| `F8` | TaskCraft window | Start recording after three seconds |
| `F9` | TaskCraft window | Start playback after three seconds |
| `F10` | Any window | Stop recording or playback, or cancel the countdown |

Use the countdown to switch to the window you want to work in. Mouse clicks use screen coordinates, so put the window back in the same place before playback.

## Privacy and safety

TaskCraft runs offline. It collects no telemetry and does not check for updates. Recordings stay in memory until you save them.

A `.taskcraft` file stores keystrokes in plain JSON. Avoid typing passwords while recording. Only play files you trust. A macro can type commands and click buttons in the active window.

Open saved macros on the same operating system you used to record them. Windows and X11 use different key codes.

## License

[MIT](LICENSE)
