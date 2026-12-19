<!-- Made by Nordan -->
<p align="center">
  <img src="assets/Bielik.svg" alt="TaskCraft logo" width="128">
</p>

<h1 align="center">TaskCraft</h1>

<p align="center">
  A native mouse and keyboard macro recorder for Windows and Linux, written in Rust with Iced.
</p>

<p align="center">
  <a href="https://rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-b7410e?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="#platforms"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-2f7bf5?style=flat-square"></a>
  <a href="#platforms"><img alt="Linux X11 and Wayland" src="https://img.shields.io/badge/Linux-X11%20%7C%20Wayland-2f7bf5?style=flat-square"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3a3a3a?style=flat-square"></a>
  <a href="https://github.com/nordandev/TaskCraft/releases/tag/0.1.0"><img alt="TaskCraft 0.1.0" src="https://img.shields.io/badge/release-0.1.0-007ec6?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://windowcraft.dev"><b>windowcraft.dev</b></a> ·
  <a href="https://github.com/nordandev/WindowCraft">WindowCraft on GitHub</a> ·
  <a href="#installation">Install</a> ·
  <a href="#importing-macros">Import</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#midi-pads">MIDI pads</a> ·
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

## Installation

Download [TaskCraft 0.1.0](https://github.com/nordandev/TaskCraft/releases/tag/0.1.0). The packages are for 64-bit Intel and AMD processors. You can compare your download with `SHA256SUMS.txt` on the release page.

### Windows

1. Extract `TaskCraft-0.1.0-windows-x64.zip`.
2. Run `taskcraft.exe` from the extracted folder. For a Start menu shortcut, open PowerShell in that folder and run `.\taskcraft.exe --install`.
3. To uninstall, close TaskCraft and remove it from Settings > Apps > Installed apps.

### Linux

TaskCraft uses ALSA for MIDI and the desktop portal for file dialogs. On Arch Linux, check that you have `alsa-lib`, `libxkbcommon`, `xdg-desktop-portal` and a portal backend with a file picker, for example `xdg-desktop-portal-gtk`. X11 also needs `libxkbcommon-x11`, XInput and XTEST. See [Wayland and Hyprland](#wayland-and-hyprland) for input permissions.

To run the AppImage, open a terminal in the download folder.

```sh
chmod +x TaskCraft-0.1.0-linux-x86_64.AppImage
./TaskCraft-0.1.0-linux-x86_64.AppImage
```

If your system cannot mount an AppImage, use the archive. Extract it into an empty folder.

```sh
tar -xzf TaskCraft-0.1.0-linux-x86_64.tar.gz
./taskcraft
```

For a launcher entry, close TaskCraft and run `./taskcraft --install` from the extracted folder. To remove the installed copy, its launcher and icon, close TaskCraft and run `~/.local/bin/taskcraft --uninstall`.

Both installers work for your account. Uninstalling keeps your original download and any macros or MIDI sets you saved. To remove a portable copy, delete the AppImage or the extracted files.

## Importing macros

Press `Ctrl+O` in the recorder and choose a file. Press `Ctrl+S` to save a converted copy as `.taskcraft`. The original stays unchanged.

| File | What TaskCraft can read |
| :--- | :--- |
| TinyTask `.rec` | 20-byte Windows event records with timing, key presses, pointer movements and left, middle or right mouse buttons |
| AutoHotkey `.ahk` | A sequence of literal commands or a single hotkey body. Supports basic `Send`, `SendInput`, `SendText`, `Sleep`, `MouseMove` and `Click` commands |
| Jitbit Macro Recorder `.mcr` | Text files with `DELAY`, `Keyboard`, `TYPE TEXT` and basic `Mouse` actions |

TaskCraft reads commands as data. It never runs a script or registers its original hotkey. Loops, variables, program launches and other unsupported commands can prevent import. Save text files as UTF-8 or UTF-16 LE with a byte order mark. Text input assumes a US keyboard layout. Explicit delays carry over. Application-specific typing speeds do not.

Mouse positions are screen coordinates. On Wayland, import keyboard actions and clicks at the current pointer position only. Use Windows or X11 for recordings with screen coordinates. `F10` is reserved for Stop. Files can contain up to 120,000 events and one hour of actions, with a file size limit of 16 MiB.

## Shortcuts

| Key | Where it works | Action |
| :--- | :--- | :--- |
| `F8` | TaskCraft window | Start recording after three seconds |
| `F9` | Any window | Start playback after three seconds if a macro is ready |
| `F10` | Any window | Stop recording or playback, or cancel the countdown |
| `Ctrl+O` | TaskCraft window | Open a macro |
| `Ctrl+S` | TaskCraft window | Save a macro |

Press `F9` directly in the target window. If another program has claimed `F9`, click Play in TaskCraft and switch windows during the countdown.

## MIDI pads

1. Record a macro or open a `.taskcraft` file.
2. Click the piano icon. Use Next to choose a MIDI input, then click Connect.
3. Click Learn, press a pad and click Assign. Replace changes an existing assignment. Undo restores the last removed or replaced macro.
4. Click Done to return to the recorder. Repeat the steps with a different macro for each pad. The blue piano button means pads are active.

Switch to the design app before pressing a pad. Each pad plays once at the selected speed. Playback skips the countdown and pauses before the first and after the last event. Press `F10` to stop. TaskCraft ignores pad hits during recording and playback. In the MIDI panel, a hit selects a pad without playing it.

TaskCraft recognizes MIDI notes and momentary Control Change buttons on channels 1 through 16. A Note Off or zero value releases the pad. One controller can have up to 128 assignments with a combined limit of 120,000 events.

In the MIDI panel, `Ctrl+S` saves the assignments and their macros together as a `.taskpads` file. Use `Ctrl+O` there to load a set, then reconnect your controller. Changes to the original macro file do not change a saved set.

## Platforms

The interface is in English. Open macros in the same environment you recorded them in. Windows, X11 and Wayland use different input formats.

Windows and X11 record screen coordinates. Put the target window back in the same place before playback.

### Wayland and Hyprland

TaskCraft uses the Wayland window backend when a Wayland display is available. It reads keyboard and mouse events through `evdev` during recording and creates temporary `uinput` devices for playback.

- Recording and global shortcuts need read access to a keyboard under `/dev/input/`. Mouse recording also needs read access to the mouse event device.
- Playback needs read and write access to `/dev/uinput`. TaskCraft leaves device permissions unchanged. Run it as your regular user.
- Put the pointer at the original starting position before pressing `F9`. Most mice report relative movement. Pointer acceleration can change where the cursor lands. Virtual mice that report absolute coordinates use a separate event format. Touchpad gestures are unsupported.
- The focused app can also receive `F9` and `F10`. Stop recording before locking your screen or switching users.

## Privacy

TaskCraft collects no telemetry and does not check for updates. Recordings stay in memory until you save them.

Both `.taskcraft` and `.taskpads` files store keystrokes in plain JSON. Avoid typing passwords while recording. Only play files you trust. A macro can type commands and click buttons in the active window.

## License

[MIT](LICENSE)
