<!-- Made by Nordan -->
# TaskCraft 1.2.0

On Windows, a quick tap of F10 could leave the Stop key in a recording and prevent playback. TaskCraft now stops at the key press even if Windows reports the shortcut later.

Saving large macros and MIDI sets uses less memory. TaskCraft writes the recording to a temporary file in small batches and replaces the previous file only after the save succeeds. Your existing `.taskcraft` and `.taskpads` files work as before.

On Wayland, the recorder can read more mouse movements in each cycle. On X11, playback sends both parts of a scroll action before waiting for a reply. The toolbar icons use less space in the app and look the same in both themes.

For Linux, download the matching `.asc` file and `taskcraft-release-key.asc`. [Verify the signature](https://github.com/nordandev/TaskCraft/blob/1.2.0/docs/signing.md#verify-a-download) before running the AppImage or extracting the `.tar.gz` archive. The TaskCraft key fingerprint is `D791 23A3 EF6F A02F 09EC 92B8 136C 2C2E D6FD B18A`.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
