<!-- Made by Nordan -->
# TaskCraft 0.3.0

If you use 0.2.1, install 0.3.0 manually. From then on, TaskCraft can install new versions automatically. If you turned off Update checks, automatic updates stay off.

## Clear current macro

Click the eraser next to Save to clear the current macro. The button is disabled when the recorder is empty and hidden in the MIDI panel.

If the current macro or imported recording is unsaved, TaskCraft asks "Discard the unsaved recording?" with Cancel focused by default. Saved macros clear right away.

Clearing resets the recorder to "No recording" and disables Play, Save and Clear. Saved `.taskcraft` files stay on disk and MIDI pad assignments stay unchanged.

## Automatic updates

Auto-update is on by default. At startup, TaskCraft checks GitHub for a newer stable release and selects the package that matches your installation.

TaskCraft waits until you finish recording or playing a macro and save or discard any changes. It checks the download size and SHA-256 hash against GitHub's release metadata before installing the update and restarting.

The header shows Pending while TaskCraft waits and Updating during the download. If the download or verification fails, click Retry to check again.

Setup and MSI updates ask Windows for administrator permission through User Account Control. Portable Windows copies, Linux AppImages and Linux `.tar.gz` binaries update in place and need write permission to the folder holding the file.

To turn automatic updates off, open Settings, turn off Auto-update and click Save. To turn them back on, click Auto-update, Allow and Save.

See the [privacy policy](https://github.com/nordandev/TaskCraft/blob/0.3.0/PRIVACY.md) for the network requests, redirect policy and file handling details.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
