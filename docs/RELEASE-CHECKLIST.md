<!-- Made by Nordan -->
# TaskCraft release checklist

## 1.2.0

On Windows x64, 64 tests passed in debug and release builds. The external TinyTask recording passed separately in the release build. Clippy passed for Windows x64, Windows ARM64 and Linux x86_64. All 63 toolbar masks produced the same pixels as 1.1.1 in both themes. The 11 logo sizes and the Windows ICO matched byte for byte.

On Windows 11 in WCTest, a quick tap of F10 initially left both Stop events in the recording. After the fix, F8 recorded ten keyboard events for `q7ą` including AltGr. F10 stopped recording and F9 replayed the same text in a new Run dialog.

On Arch Linux in ArchTest, 68 release tests passed under X11 (Xvfb) and 68 under Hyprland (Wayland). The external TinyTask recording passed separately on X11. X11 replayed six scroll steps in each of four directions. On Hyprland, playback reproduced 540 axis events from a virtual mouse in order. Auto clicker sent five key presses in both sessions. The package update test runs in CI with both Linux downloads.

## 1.1.1

This release adds detached OpenPGP signatures for the Linux AppImage and archive. Use the tag workflow for package checks. Local application tests, VM sessions and hardware checks were skipped for this release.

## 1.1.0

On Windows x64, all 63 tests passed in debug and release builds, including the TinyTask import fixture. Clippy passed for Windows x64, Windows ARM64 and Linux x86_64.

On Windows 11 build 26300 in Hyper-V (WCTest), the local x64 Portable build passed its preferences cleanup test. The local x64 MSI and Setup packages passed 1.0.0 to 1.1.0 upgrades in silent mode and with the app's update script, which also verified the restart. In the interactive run, the script relaunched TaskCraft with the install folder as its working directory, ran uninstall while the window was open, and verified that `Program Files\TaskCraft` was removed and the test window closed. Installed executables matched the portable build. Upgrades preserved preferences and kept the Start menu shortcut. Removal cleared preferences and kept saved macros and MIDI sets. Recording and playback worked in another window, including AltGr, F10 delay cancellation, and AutoHotkey and Jitbit imports.

In separate manual tests with an unsaved recording open during silent MSI removal and Installed apps Setup removal, `Program Files\TaskCraft` was removed while TaskCraft stayed open. Both runs saved the recording with Ctrl+S (8 events for MSI and 12 for Setup, including AltGr) and closed with Alt+F4.

On Arch Linux Live x86_64 in ArchTest, all 69 tests passed under X11 (Xvfb). Under Hyprland (Wayland), 68 passed and the screen-coordinate TinyTask fixture was skipped. Both Linux update paths passed with local 1.0.0 packages, and the AppImage and tarball contained the same release executable. On Hyprland, the AppImage recorded and played back a macro, and F6 with no delay sent the first key. Under X11, virtual MIDI input through ALSA Midi Through triggered a macro.

These local package tests did not cover Windows ARM64 hardware, a physical MIDI controller or published 1.1.0 downloads.

## 1.0.0

On Windows x64, all 51 tests passed in debug and release builds, including the TinyTask import fixture. Clippy passed for Windows x64, Windows ARM64 and Linux x86_64.

On Windows build 26300 in Hyper-V, the window reported a 64-pixel large icon and a 16-pixel small icon. F6 started and stopped Auto clicker at the 100/s setting. A separate window received 20 clicks for 10 Double repeats and 10 key presses for 10 Single repeats. F10 cancelled a three-second delay before any clicks reached the window.

On Arch Linux x86_64 under Hyprland, 50 release tests passed. The TinyTask fixture uses screen coordinates and was skipped on Wayland. All 51 tests passed with the X11 backend selected without a live X11 desktop. The Wayland window reported the class `dev.nordan.TaskCraft`. F6 started Auto clicker and F10 stopped it. The MIDI panel listed the ALSA Midi Through port. Esc returned to the recorder, which recorded and replayed a two-event macro.

For both Windows architectures, Setup contained the standalone MSI and the MSI contained the matching portable executable. On Windows x64 in Hyper-V, the update script upgraded both MSI and Setup installations from 0.3.0 to 1.0.0. The installed executable matched the portable build. Both runs verified the Start menu shortcut, restart and removal.

On Arch Linux, the AppImage and tarball contained the same executable as the release build. The AppImage opened on Hyprland. Installation and removal in a temporary home directory kept the test macro and MIDI set.

Windows ARM64 hardware and a physical MIDI controller were not tested.

## 0.3.0

All 47 tests passed on Windows x64 in debug and release builds. On Arch Linux x86_64 under Wayland, 46 passed and one TinyTask test was ignored. With the X11 backend selected, all 47 passed without a live X11 desktop. Clippy passed on Windows x64, Windows ARM64 and Linux x86_64.

In WCTest, keyboard navigation activated Clear on an unsaved recording. Cancel kept the recording and Discard cleared it. The MSI and Setup update scripts upgraded from 0.2.1 to local 0.3.0 packages and verified the version, installed executable hash, restart and removal.

Windows portable updates were tested by simulating an older version so the updater downloaded and started the public 0.2.1 portable package. Linux updates were simulated in offline ArchTest with local copies of the official 0.2.1 AppImage and `.tar.gz` packages. In both runs, the updated AppImage and binary matched the source package and restarted.

On Arch Linux under Wayland, the 0.3.0 AppImage recorded four events. Cancel kept the recording and Discard cleared it. The executables in the AppImage and archive matched the release build. Installation and removal in a temporary home directory left only the test macro and MIDI set.

For both Windows architectures, Setup contained the standalone MSI and the MSI contained the matching portable executable. ARM64 hardware and a physical MIDI controller were not tested.

## 0.2.1

All 43 tests passed on Windows x64 in debug and release builds. On Arch Linux x86_64 under Hyprland, 41 passed and the external TinyTask fixture was skipped. All 42 passed with the X11 backend selected. This run did not use a live X11 desktop. Clippy passed on Windows x64, Windows ARM64 and Linux x86_64.

The AppImage recorded and played a four-event macro with Sounds off by default. After enabling Sounds in Settings, the output from a virtual ALSA device matched the PCM samples in all five WAV files. This test did not use speakers.

On Windows 11 build 26300, typing `kl` with TaskCraft in focus recorded four events. F9 typed `kl` in the Run dialog. In Keyboard mode with Auto trim on, the tester typed Shift+A in TaskCraft, B on the desktop and C back in TaskCraft. The recording had eight events in 1.6 seconds. Playback typed `Abc` once. The mouse clicks that changed focus stayed out of the macro.

On Arch Linux with KWin 6.8.4 on Wayland, a test of the recording and playback code read back all three expected cursor positions. On Hyprland, the AppImage recorded four events with F6 and Ctrl+F8. Ctrl+F7 played them back. Installation and removal in a temporary home kept the test macro and MIDI set. The Linux executables in both packages matched the release build.

On Hyprland, the 0.2.1 AppImage showed Failed under Update checks without a network connection. After a restart with network access it showed Current. The test did not cover opening a newer release in a browser.

The final Windows x64 packages passed 34 checks in WCTest. The silent MSI upgrade from 0.2.0 preserved the preferences file. After each silent installation with Setup or MSI, the app opened from the Start shortcut and closed normally. Removal cleared preferences, preserved the test macro and MIDI set, and left PATH unchanged. Earlier builds also blocked a conflicting 0.1.1 install.

The x64 and ARM64 Setup files contained the standalone MSIs. Each MSI contained the matching portable executable. SHA-256 checks passed for all eight packages and the third-party notices.

CachyOS, ARM64 hardware, interactive installation and a physical MIDI controller have not been tested for 0.2.1.

## 0.2.0

All 33 tests passed on Windows x64 and Arch Linux x86_64 under X11. On Hyprland, 32 passed. The external TinyTask recording needs screen coordinates, so it ran only on Windows and X11. Clippy passed for Windows x64 and the Linux x86_64 cross-target.

On WCTest, F8 recorded one key in the Windows Run dialog. F10 stopped recording and F9 replayed the key. Settings showed the result of the GitHub check. Both delays were off until enabled. The x64 and ARM64 Setup files contained the standalone MSIs, and the EXE in each MSI matched its portable build.

Before the last UI change (removal of the idle hint), the x64 installers passed 30 checks in WCTest on Windows 11 build 26300. Both blocked an existing 0.1.1 installation and created a shared Start shortcut on a clean system. Uninstalling cleared preferences, kept the test macro and MIDI set, and left PATH unchanged. These tests used silent mode and one account. Windows Search and interactive removal have not been tested for 0.2.0.

On Arch Linux, F8 recorded text in another window, F10 stopped recording and F9 replayed the text. On X11, the same test passed with F6, Ctrl+F8 and Ctrl+F7 after a restart. The GitHub check returned Current. X11 needs `libxkbcommon-x11`. Without it, the app exited at startup.

On Hyprland, the terminal also received the shortcut keys. With the network disconnected, Settings showed Failed and recording still worked. Both countdowns worked separately. F10 cancelled the playback countdown. After restarting the AppImage, Settings still showed Light, Record delay at 3 s, Playback delay off and Update checks off.

The executables in the AppImage and tarball matched the release build. Installation and removal in a temporary home directory left only the test macro and MIDI set. ARM64 hardware and a physical MIDI controller have not been tested for 0.2.0.

## 0.1.1

All 26 tests passed on Windows 11 x64 build 26300 and Arch Linux under X11. On Hyprland, 25 passed and the external TinyTask fixture was skipped. Recording, playback and custom shortcuts worked in all three sessions. The active Wayland app also received the shortcuts.

On WCTest, Setup and MSI both passed interactive and silent installation and removal. Windows Search opened TaskCraft and Installed apps showed one entry. Both installers blocked a conflicting 0.1.0 installation. Uninstalling removed settings and kept the test macro and MIDI set. The x64 portable EXE opened. The ARM64 installer payloads matched the ARM64 executable but were not run on ARM64 hardware.

The final AppImage launched on Hyprland. Its executable matched the tarball and the release build. Linux installation and removal ran under a temporary home directory. A physical MIDI controller was not tested.

## 0.1.0

All 26 tests passed on Windows and Arch Linux under X11, including the optional TinyTask fixture. The AppImage played local samples of all three import formats in an X11 terminal. The archive and AppImage contained the same Linux executable. Installation and removal ran under a regular user account on Windows 11 build 26300 and in a separate home directory on Arch Linux. The final AppImage was not tested on Wayland or with a physical MIDI controller.

## Build and test

1. Check the version in both Cargo manifests and lockfiles. Update the changelog, README and release notes. Match the README download links to the package names and verify them after publication.
2. Run `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --release --locked` on each target.
3. For the optional import test, download [anivers-farm.rec](https://github.com/TinyTaskEditor/Tinytask-Macro-Editor/blob/main/fixtures/anivers-farm.rec). Check that `git hash-object` returns `60c548dfe4ca07917f841f00eea5f264e9aff06d`. Set `TASKCRAFT_REC_SAMPLE` to the file path on Windows or X11 and run `cargo test --release --locked tiny_task_external_recording -- --ignored`. This test only reads the file.
4. Run `cargo build --release --locked` after the tests. Keep the two x86_64 builds separate.
5. Test recording, playback and Auto clicker in a disposable desktop session. Check F8, F9, F10 and F6 from another window. Test Record delay, Auto clicker Start delay and Stop during the pause between repeated playback passes. Disable Auto-update, save, reopen and check that the choice persists. Test Clear on saved and unsaved macros, and test opening and saving macros and MIDI sets. Import small macros with known output. Test the installer twice and confirm removal leaves saved macros and pad sets intact.

## Packages

- On Windows, use PowerShell 5.1, Node.js, the MSVC x64 and ARM64 build tools and the Rust target `aarch64-pc-windows-msvc`. The ARM64 build also needs `clang-cl` for `aws-lc-sys`. If Visual Studio cannot find it, point `CC_aarch64_pc_windows_msvc` at the LLVM executable. Run `.\packaging\windows\build.ps1` from the repository root. The script verifies the WiX archive and writes Setup, MSI and portable files for both architectures to `dist/`. Use `-Architecture x64` for an x64 build alone.
- For each architecture, extract the MSI from Setup and compare it with the standalone MSI. Compare the installed executable with the portable EXE. In a Windows VM, test Start search, removal from Installed apps and silent installation. Check the shared Start shortcut and the installation path under Program Files. Removal should delete the install folder under Program Files even while TaskCraft is open, clear the preferences in each profile, keep saved macros and MIDI sets, and leave the user PATH unchanged.
- On Linux, download the [x86_64 AppImage runtime](https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64) to `target/runtime-x86_64`. The SHA-256 used for 0.2.1 was `617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46`. Review any runtime change before packaging.
- From the repository root, run `cargo run --manifest-path packaging/Cargo.toml --release --locked -- target/release/taskcraft`. For a cross-build, pass the target-specific executable path. The tool writes the AppImage and tarball to `dist/`.
- Extract each package and compare its executable with the build. Run the AppImage directly. Write SHA-256 hashes for all eight packages and `THIRD-PARTY-NOTICES.md` to `SHA256SUMS.txt`.

## Repeat the Windows upgrade test

Use an elevated PowerShell session in a clean WCTest guest. Copy the repository scripts, the previous release's verified x64 downloads into `previous/` and the candidate's x64 downloads into `dist/`. Keep the original filenames. Run from the repository root.

```powershell
./.github/ci/test-windows.ps1 -Architecture x64 -Previous 1.1.1 -Version 1.2.0
./.github/ci/test-windows.ps1 -Architecture x64 -Previous 1.1.1 -Version 1.2.0 -Interactive
```

The first run uses silent installers. The second runs the app's update script and waits for the restarted window to close. It then relaunches TaskCraft with the install folder as its working directory, runs uninstall with the window open, and checks that the install folder is removed and the test window closes. Both runs compare the installed executable with Portable and check saved macros, MIDI sets and preferences. Use the versions under test in both commands.

## Publish

1. Check the CI summary on the reviewed commit. Pushes, pull requests and manual CI runs build test artifacts only. The Windows jobs test Portable and upgrade both MSI and Setup from the highest earlier stable version on x64 and ARM64. The Linux job checks the tarball and AppImage against the release executable and exercises both update paths.
2. Run the interactive checks in WCTest and ArchTest. Include global shortcuts, AltGr, recording and playback in other apps, the update prompt and restart, and UI responsiveness. Cover X11, Wayland and Hyprland. Test physical MIDI input on hardware or with device passthrough.
3. After approval, push a plain version tag without a `v` prefix. A suffix such as `-rc1` selects a pre-release. The tag must match the Cargo version and have a matching release notes file. The Release workflow runs CI on the tag and publishes the eight tested packages, notices and checksums only after every job passes.
4. Download the published files and verify their hashes and GitHub asset digests against the workflow's `release` artifact.
5. [Sign the verified Linux packages locally](signing.md#sign-a-release). After approval, attach the signatures and public key to the release and verify the downloads.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](../README.md#current-support).
