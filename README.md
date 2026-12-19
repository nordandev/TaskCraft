<!-- Made by Nordan -->
<p align="center">
  <img src="assets/Bielik.svg" alt="TaskCraft logo" width="128">
</p>

<h1 align="center">TaskCraft</h1>

<p align="center">
  A native mouse and keyboard macro recorder for Windows and Linux (X11), written in Rust with Iced.
</p>

<p align="center">
  <a href="https://rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-b7410e?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="#platforms"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-2f7bf5?style=flat-square"></a>
  <a href="#platforms"><img alt="Linux X11" src="https://img.shields.io/badge/Linux-X11-2f7bf5?style=flat-square"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3a3a3a?style=flat-square"></a>
  <a href="#platforms"><img alt="Version 0.1.0 in development" src="https://img.shields.io/badge/dev-0.1.0-007ec6?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://windowcraft.dev"><b>windowcraft.dev</b></a> ·
  <a href="https://github.com/nordandev/TaskCraft">TaskCraft on GitHub</a> ·
  <a href="https://github.com/nordandev/WindowCraft">WindowCraft on GitHub</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#platforms">Platforms</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#license">License</a>
</p>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>Record</h3>
      Capture mouse movements, clicks, scrolling and keystrokes. TaskCraft keeps the pauses between actions.
    </td>
    <td width="25%" valign="top">
      <h3>Playback speed</h3>
      Slow a macro down to 25% or speed it up to 800%. At 100%, it plays at the recorded pace.
    </td>
    <td width="25%" valign="top">
      <h3>Repeat</h3>
      Choose a repeat count or set Repeat to Loop. Press F10 to stop, even when another window has focus.
    </td>
    <td width="25%" valign="top">
      <h3>Local files</h3>
      Save a recording as a <code>.taskcraft</code> file and open it again later. TaskCraft runs offline.
    </td>
  </tr>
</table>

## Shortcuts

| Key | Where it works | Action |
| :--- | :--- | :--- |
| `F8` | TaskCraft window | Start recording after three seconds |
| `F9` | TaskCraft window | Start playback after three seconds |
| `F10` | Any window | Stop recording or playback, or cancel the countdown |
| `Ctrl+O` | TaskCraft window | Open a macro |
| `Ctrl+S` | TaskCraft window | Save a macro |

Use the countdown to switch to the window you want to work in. Mouse clicks use screen coordinates, so put the window back in the same place before playback.

## Platforms

TaskCraft 0.1.0 is in development for Windows and Linux. The interface is in English. On Linux, TaskCraft requires an X11 session. Wayland is not supported yet.

Open saved macros on the same operating system you used to record them. Windows and X11 use different key codes.

## Privacy

TaskCraft collects no telemetry and does not check for updates. Recordings stay in memory until you save them.

A `.taskcraft` file stores keystrokes in plain JSON. Avoid typing passwords while recording. Only play files you trust. A macro can type commands and click buttons in the active window.

## License

[MIT](LICENSE)
