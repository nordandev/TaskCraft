<!-- Made by Nordan -->
# TaskCraft privacy policy

TaskCraft collects no telemetry, analytics or crash reports. Recordings stay in memory until you save them.

## Update checks

Starting with 0.2.0, TaskCraft checks for updates at startup. To turn off the check, open Settings, set Update checks to Off and click Save. TaskCraft remembers that choice and makes no network requests while checks are off.

To turn checks back on, click Update checks, Allow and Save. Reset defaults followed by Save also turns checks back on. In either case, TaskCraft checks for updates as soon as you save.

### What GitHub receives

TaskCraft sends an HTTPS GET request to GitHub's latest release API.

```text
https://api.github.com/repos/nordandev/TaskCraft/releases/latest
```

GitHub sees your IP address and request headers, including `User-Agent: TaskCraft` and `Accept: application/vnd.github+json`. The [GitHub General Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) explains how GitHub handles this data. TaskCraft sends no macros, settings or device identifiers.

TaskCraft follows no redirects. It compares the release tag with its own version on your computer and ignores drafts and prereleases. When a newer stable release is available, click Get to open [GitHub Releases](https://github.com/nordandev/TaskCraft/releases/latest) in your browser. TaskCraft never downloads or installs updates automatically.

## Local files

TaskCraft saves a preferences file when you change the defaults.

| System | File |
| :--- | :--- |
| Windows | `%LOCALAPPDATA%\dev.nordan.TaskCraft.json` |
| Linux | `$XDG_CONFIG_HOME/dev.nordan.TaskCraft.json` or `~/.config/dev.nordan.TaskCraft.json` if the variable is unset or relative |

Uninstalling removes preferences. On Windows, removing an all-users installation clears the preferences file from user profiles. For a portable copy, run the executable with `--purge-data` to clear your preferences.

Saved `.taskcraft` macros and `.taskpads` MIDI sets store keystrokes and other actions as plain JSON. They remain on your computer after you uninstall TaskCraft. Stop recording before you type a password and only play files you trust.

Follow [SECURITY.md](SECURITY.md) to report a security issue privately.
