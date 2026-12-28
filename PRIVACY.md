<!-- Made by Nordan -->
# TaskCraft privacy policy

TaskCraft collects no telemetry, analytics or crash reports. Recordings stay in memory until you save them.

## Automatic updates

Starting with 0.3.0, TaskCraft checks GitHub for updates at startup and installs newer stable releases automatically. Auto-update uses the existing `check_updates` preference, which is on by default. If you turned off Update checks in 0.2.1, Auto-update stays off.

To turn automatic updates off, open Settings, turn off Auto-update and click Save. TaskCraft stops checking for updates and discards any pending update. A check or download already in progress may finish, but TaskCraft ignores the result.

To turn automatic updates back on, open Settings, click Auto-update, click Allow and click Save. TaskCraft checks for updates as soon as you save. Reset defaults keeps your Auto-update preference. If TaskCraft cannot read an existing settings file, it turns update checks off for that session and makes no network requests.

TaskCraft waits before it starts a download and again before installation. It waits during recording, playback, countdowns and MIDI pad assignment. It also waits while Auto clicker, Settings or a confirmation prompt is open or you have an unsaved macro or MIDI set.

### What GitHub receives

With Auto-update on, TaskCraft checks GitHub at startup, when you enable the setting and when you click Retry. Each check sends an HTTPS GET request to GitHub's latest release API.

```text
https://api.github.com/repos/nordandev/TaskCraft/releases/latest
```

GitHub sees your IP address and request headers, including `User-Agent: TaskCraft` and `Accept: application/vnd.github+json`. This request uses HTTPS only, times out after 10 seconds, reads at most 512 KiB and follows no redirects.

TaskCraft compares version numbers on your computer and ignores drafts and prereleases. For a newer stable release, it selects the package that matches your installation. GitHub must report a size of at most 64 MiB and a SHA-256 digest before TaskCraft requests the package by its numeric ID.

```text
https://api.github.com/repos/nordandev/TaskCraft/releases/assets/<asset-id>
```

That request sends `User-Agent: TaskCraft` and `Accept: application/octet-stream` over HTTPS with a 90-second timeout. It follows at most one HTTPS `302` redirect, and only to `https://release-assets.githubusercontent.com/` or `https://objects.githubusercontent.com/`. Any other host, plain HTTP URL or second redirect is rejected.

The [GitHub General Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) explains how GitHub handles IP addresses and request headers. TaskCraft sends no macros, settings or device identifiers.

Before writing or running an update, TaskCraft checks that the downloaded byte count and SHA-256 hash match the asset size and digest from GitHub's release metadata.

### Permissions and files during updates

- Windows Setup and MSI installations are identified through `Executable` and `Bundle` values under `HKLM\Software\Nordan.TaskCraft`. TaskCraft writes the verified installer to a temporary folder, starts a PowerShell script and closes itself. The script waits for TaskCraft to exit, checks the file's SHA-256 hash again and runs Setup or `msiexec.exe` in passive mode without rebooting. Installing into `Program Files\TaskCraft` asks for administrator permission through Windows User Account Control. The script deletes the temporary installer and folder afterward and restarts TaskCraft.
- Windows portable copies write the verified executable to a temporary folder, replace the running executable in place and restart it. This needs write permission to the folder holding the portable EXE.
- Linux AppImages check that `APPIMAGE` is an absolute path to an AppImage file (not a symlink), write the verified AppImage to a temporary file in the same directory, preserve file permissions, replace the file and restart it. This needs write permission to the AppImage's directory.
- Linux `.tar.gz` binaries (run from an extracted folder or `~/.local/bin/taskcraft`) extract only the `taskcraft` ELF executable from the verified archive into a temporary file in the same directory, preserve file permissions, replace the binary and restart it. This needs write permission to the binary's directory.

If the download or verification fails, TaskCraft keeps the current version and shows Retry in the header.

## Sound cues

Optional sound cues are off by default. The five WAV files are embedded in TaskCraft and play locally through WinMM on Windows or ALSA on Linux. They make no network requests and write no files to disk. MIDI pads and Auto clicker stay silent.

## Local files

On KDE Plasma with Wayland, TaskCraft loads a temporary KWin script when you record the mouse. The script reports cursor positions and desktop size to TaskCraft over the local session bus. These coordinates stay on your computer. TaskCraft deletes the temporary script file once the script starts and asks KWin to unload it when recording ends. Keyboard-only recording skips this step.

TaskCraft saves a preferences file (including Auto clicker options) when you change the defaults.

| System | File |
| :--- | :--- |
| Windows | `%LOCALAPPDATA%\dev.nordan.TaskCraft.json` |
| Linux | `$XDG_CONFIG_HOME/dev.nordan.TaskCraft.json` or `~/.config/dev.nordan.TaskCraft.json` if the variable is unset or relative |

Uninstalling removes preferences. On Windows, Setup and MSI installations also remove their `HKLM\Software\Nordan.TaskCraft` values and clear the preferences file from user profiles. For a portable copy, run the executable with `--purge-data` to clear your preferences.

Saved `.taskcraft` macros and `.taskpads` MIDI sets store keystrokes and other actions as plain JSON. They remain on your computer after you uninstall TaskCraft. Stop recording before you type a password and only play files you trust.

Follow [SECURITY.md](SECURITY.md) to report a security issue privately.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](README.md#current-support).
