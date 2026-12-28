<p align="center">
  <img src="assets/Bielik.svg" alt="TaskCraft logo" width="128">
</p>

<h1 align="center">TaskCraft</h1>

<p align="center">
  A native mouse and keyboard macro recorder and auto clicker for Windows and Linux, written in Rust with Iced.
</p>

<p align="center">
  <a href="https://rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-b7410e?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="#windows"><img alt="Windows x64 and ARM64" src="https://img.shields.io/badge/Windows-x64%20%7C%20ARM64-2f7bf5?style=flat-square"></a>
  <a href="#platforms"><img alt="Linux X11 and Wayland" src="https://img.shields.io/badge/Linux-X11%20%7C%20Wayland-2f7bf5?style=flat-square"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3a3a3a?style=flat-square"></a>
  <a href="https://github.com/nordandev/TaskCraft/releases/tag/1.2.0"><img alt="TaskCraft 1.2.0" src="https://img.shields.io/badge/release-1.2.0-007ec6?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://windowcraft.dev/taskcraft/"><b>TaskCraft website</b></a> ·
  <a href="https://windowcraft.dev/docs/taskcraft/">User guides</a> ·
  <a href="#installation">Install</a> ·
  <a href="#auto-clicker">Auto clicker</a> ·
  <a href="#importing-macros">Import</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#midi-pads">MIDI pads</a> ·
  <a href="#platforms">Platforms</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#license">License</a> ·
  <a href="#current-support">Support</a>
</p>

<p align="center">
  <img src="assets/screenshots/recorder.webp" alt="TaskCraft recorder in dark theme with a loaded macro" width="420">
  <img src="assets/screenshots/playback.webp" alt="TaskCraft playing a macro in light theme" width="420">
</p>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>Record</h3>
      Capture mouse movements, clicks, scrolling and keystrokes. TaskCraft keeps the pauses between actions.
    </td>
    <td width="25%" valign="top">
      <h3>Playback</h3>
      Play macros at 25% to 800% speed and repeat a set number of times or loop. Press F10 to stop in any window.
    </td>
    <td width="25%" valign="top">
      <h3>Auto clicker</h3>
      Repeat a mouse button or single key at 1 to 100 repeats per second. Press F6 to start or stop from any window.
    </td>
    <td width="25%" valign="top">
      <h3>Local files</h3>
      Save macros as <code>.taskcraft</code> files and MIDI sets as <code>.taskpads</code> files. You can record and play macros offline.
    </td>
  </tr>
</table>

## Installation

Download [TaskCraft 1.2.0](https://github.com/nordandev/TaskCraft/releases/tag/1.2.0). You can check your download against `SHA256SUMS.txt` on the release page. If you use 0.3.0 or later with Auto-update on, TaskCraft checks for the update at startup. On earlier versions, install 1.2.0 manually.

### Windows

Choose x64 for Intel or AMD processors and ARM64 for Windows on Arm. If you installed 0.1.0 or 0.1.1, close TaskCraft and uninstall it from Settings > Apps > Installed apps before running the 1.2.0 installer. Skip this step if you used a portable copy.

| Download | x64 | ARM64 |
| :--- | :--- | :--- |
| Setup wizard | [Setup EXE](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-x64-setup.exe) | [Setup EXE](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-arm64-setup.exe) |
| Windows Installer | [MSI](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-x64.msi) | [MSI](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-arm64.msi) |
| Run without installing | [Portable EXE](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-x64-portable.exe) | [Portable EXE](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-arm64-portable.exe) |

Use either Setup or MSI. Both install TaskCraft in `Program Files\TaskCraft` for all users. Each Windows account has its own settings. Open Start and type `TaskCraft` to launch it. To uninstall, close TaskCraft and remove it from Settings > Apps > Installed apps. This removes preferences from all user profiles and keeps saved macros and MIDI sets.

### Linux

TaskCraft uses ALSA for MIDI and sound cues, and the desktop portal for file dialogs. On Arch Linux, check that you have `alsa-lib`, `libxkbcommon`, `xdg-desktop-portal` and a portal backend with a file picker, for example `xdg-desktop-portal-gtk`. X11 also needs `libxkbcommon-x11`, XInput and XTEST. See [Wayland and Hyprland](#wayland-and-hyprland) for input permissions.

The AppImage and the Linux archive each have a separate `.asc` file. [Verify the OpenPGP signature](docs/signing.md#verify-a-download) before running or extracting either download.

Download the [AppImage](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-linux-x86_64.AppImage) and open a terminal in the download folder.

```sh
chmod +x TaskCraft-1.2.0-linux-x86_64.AppImage
./TaskCraft-1.2.0-linux-x86_64.AppImage
```

If your system cannot mount an AppImage, download the [archive](https://github.com/nordandev/TaskCraft/releases/download/1.2.0/TaskCraft-1.2.0-linux-x86_64.tar.gz). Extract it into an empty folder.

```sh
tar -xzf TaskCraft-1.2.0-linux-x86_64.tar.gz
./taskcraft
```

For a launcher entry, close TaskCraft and run `./taskcraft --install` from the extracted folder. To remove the installed copy, its launcher and icon, close TaskCraft and run `~/.local/bin/taskcraft --uninstall`.

Uninstalling keeps your original download and any macros or MIDI sets you saved. For a portable copy, run the executable with `--purge-data` to clear preferences before deleting the executable or extracted files.

## Auto clicker

Click the cursor icon to open Auto clicker. Press `F6` from the recorder or Auto clicker to start, even when another window has focus. You have one second by default to move the pointer or switch windows. Press `F6` again or `F10` to stop. When stopped, click the back arrow or press `Esc` to return to the recorder.

![TaskCraft Auto clicker in dark theme](assets/screenshots/clicker.webp)

Click `Left click` and press the mouse button or key you want to repeat. Press `Esc` to cancel. Choose Single for one press per repeat or Double for two. At 10/s, Double sends 20 presses per second.

Drag Speed or use the arrow keys to set 1 to 100 repeats per second. Leave Repeat on Loop or use + and - to pick a count up to 5000. Click Start delay to cycle through Off, 1 s, 3 s and 5 s. TaskCraft saves these choices automatically.

## Importing macros

Press `Ctrl+O` in the recorder and choose a file. Press `Ctrl+S` to save a converted copy as `.taskcraft`. The original stays unchanged.

| File | What TaskCraft can read |
| :--- | :--- |
| TinyTask `.rec` | 20-byte Windows event records with timing, key presses, pointer movements and left, middle or right mouse buttons |
| AutoHotkey `.ahk` | A sequence of literal commands or a single hotkey body. Supports basic `Send`, `SendInput`, `SendText`, `Sleep`, `MouseMove` and `Click` commands |
| Jitbit Macro Recorder `.mcr` | Text files with `DELAY`, `Keyboard`, `TYPE TEXT` and basic `Mouse` actions |

TaskCraft reads commands as data. It never runs a script or registers its original hotkey. Loops, variables, program launches and other unsupported commands can prevent import. Save text files as UTF-8 or UTF-16 LE with a byte order mark. Text input assumes a US keyboard layout. Explicit delays carry over. Application-specific typing speeds do not.

Mouse positions are screen coordinates. On Wayland, import keyboard actions and clicks at the current pointer position only. Use Windows or X11 for recordings with screen coordinates. If a macro uses your Stop shortcut, change that shortcut in Settings first. Files can contain up to 120,000 events and one hour of actions, with a file size limit of 16 MiB.

## Shortcuts

Click the gear to open Settings. Click or drag the theme switch next to Capture to choose Dark or Light. To change a shortcut, click it and press the new keys. Click Save to keep your changes. To restore default settings, shortcuts and Auto clicker options, click Reset defaults and then Save. This keeps your choice for automatic updates.

![TaskCraft Settings in dark theme with defaults](assets/screenshots/settings.webp)

Click the eraser next to Save ("Clear current macro") to clear the recorder. TaskCraft asks before discarding an unsaved macro. Saved files and MIDI pad assignments stay unchanged.

In Settings, click the button next to Capture to cycle through Both, Keyboard and Mouse. Both is the default. Keyboard ignores mouse input. Mouse ignores keystrokes except the Stop shortcut. Auto trim is on by default and removes pauses before the first recorded action and after the last one while keeping key holds and pauses between actions. Turn it off to keep leading and trailing pauses. Both options apply to new recordings only.

Recording and playback start immediately by default. Turn on Record delay for a three-second countdown before recording. Playback has no countdown.

Sounds are off by default. Turn on Sounds and click Save to hear a short cue when recording or playback starts or finishes. A fifth cue plays if you cancel a countdown or stop playback early. TaskCraft plays the cues locally through WinMM on Windows or ALSA on Linux. MIDI pads and Auto clicker stay silent.

| Default key | Where it works | Action |
| :--- | :--- | :--- |
| `F8` | Any window | Start recording |
| `F9` | Any window | Play the current macro |
| `F10` | Any window | Stop recording, playback or Auto clicker, or cancel a countdown |
| `F6` | Any window | Start or stop Auto clicker |
| `Ctrl+O` | TaskCraft window | Open a macro or MIDI set (fixed) |
| `Ctrl+S` | TaskCraft window | Save a macro or MIDI set (fixed) |
| `Esc` | Settings, Auto clicker or MIDI panel | Cancel changes in Settings or return to the recorder (fixed) |

You can change Record, Play, Stop and Auto clicker. Pick a function key or combine Ctrl or Alt with a letter or digit. Windows reserves F12. Auto clicker also accepts the middle mouse button and either side button. The repeated input must differ from the keys or buttons used to start and stop Auto clicker, even if a shortcut includes modifiers.

When you upgrade, TaskCraft restores the fixed shortcuts and reassigns conflicts to free function keys. If you already use F6, check Settings for your Auto clicker shortcut.

Use Tab or Shift+Tab to move between controls, Left or Right on the theme switch and Auto clicker Speed slider, and Enter or Space to activate a control. A mouse click hides the focus ring. See [Accessibility](ACCESSIBILITY.md) for keyboard instructions and known limitations.

## MIDI pads

1. Record a macro or open a `.taskcraft` file.
2. Click the piano icon. TaskCraft scans MIDI inputs in the background. Use Next to choose a MIDI input, then click Connect.
3. Click Learn, press a pad and click Assign. Replace changes an existing assignment. Undo restores the last removed or replaced macro.
4. Click the back arrow (or press `Esc`) to return to the recorder. Repeat the steps with a different macro for each pad. The blue piano button means pads are active.

![TaskCraft MIDI pads panel in dark theme with a sample pad set](assets/screenshots/midi.webp)

Switch to the target app before pressing a pad. Each pad plays once at the selected speed. Playback starts immediately without sound cues or pauses before the first and after the last event. Press `F10` to stop. TaskCraft ignores pad hits during recording and playback, and while Auto clicker, Settings or a confirmation prompt is open. In the MIDI panel, a hit selects a pad without playing it.

TaskCraft recognizes MIDI notes and momentary Control Change buttons on channels 1 through 16. A Note Off or zero value releases the pad. One controller can have up to 128 assignments with a combined limit of 120,000 events.

In the MIDI panel, `Ctrl+S` saves the assignments and their macros together as a `.taskpads` file. Use `Ctrl+O` there to load a set, then reconnect your controller. Changes to the original macro file do not change a saved set.

## Platforms

The interface is in English. Open macros in the same environment you recorded them in. Windows, X11 and Wayland use different input formats.

Windows and X11 record screen coordinates. Put the target window back in the same place before playback. If you assign `Middle click`, `Mouse 4` or `Mouse 5` to Auto clicker on Windows or X11, the click still passes through to the active window.

### Wayland and Hyprland

TaskCraft uses the Wayland window backend when a Wayland display is available. It reads keyboard and mouse events through `evdev` during recording and creates temporary `uinput` devices for playback and Auto clicker.

- Recording and global keyboard shortcuts need read access to a keyboard under `/dev/input/`. Mouse recording and a mouse-button Auto clicker shortcut need read access to the mouse event device.
- Playback and Auto clicker need read and write access to `/dev/uinput`. TaskCraft leaves device permissions unchanged. Run it as your regular user.
- On KDE Plasma, mouse recording uses a temporary KWin script over the local session bus to read screen positions after pointer acceleration. This needs KWin scripting access and is skipped in Keyboard mode. Keep the same display layout and scaling for playback. If an older macro misses its target, record it again in 0.2.1 or later.
- For relative recordings, put the pointer at the original starting position before pressing `F9`. Other Wayland desktops still use relative movement for most mice. Pointer acceleration can change where the cursor lands. Touchpad gestures are unsupported.
- The focused app can also receive your Record, Play, Stop and Auto clicker shortcuts. Choose keys that the app does not use. Stop recording before locking your screen or switching users.

## Privacy

TaskCraft collects no telemetry. Recordings stay in memory until you save them.

By default, TaskCraft checks GitHub for updates at startup. When a newer stable release is available, it downloads the matching package, checks its SHA-256 hash against GitHub's release metadata, installs it once TaskCraft is idle (with Auto clicker closed and all changes saved), and restarts.

Setup and MSI updates ask Windows for administrator permission. Portable Windows copies, Linux AppImages and Linux `.tar.gz` binaries need write permission to the folder that holds the file. GitHub sees your IP address and the request headers. TaskCraft sends no macros or settings. To turn off automatic updates, open Settings, turn off Auto-update and click Save. See the [privacy policy](PRIVACY.md) for details.

TaskCraft stores your preferences and Auto clicker options in `%LOCALAPPDATA%\dev.nordan.TaskCraft.json` on Windows and `$XDG_CONFIG_HOME/dev.nordan.TaskCraft.json` on Linux. If `XDG_CONFIG_HOME` is unset or relative, it uses `~/.config`.

Both `.taskcraft` and `.taskpads` files store keystrokes in plain JSON. Avoid typing passwords while recording. Only play files you trust. A macro can type commands and click buttons in the active window.

## License

[MIT](LICENSE)

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs.

We still review [bug reports](https://github.com/nordandev/TaskCraft/issues/new?template=bug_report.yml) and [pull requests](https://github.com/nordandev/TaskCraft/pulls). If you submit a fix, tell us how you tested it.

[Report security issues privately](SECURITY.md#reporting-a-vulnerability).
