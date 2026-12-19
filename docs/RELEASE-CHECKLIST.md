<!-- Made by Nordan -->
# TaskCraft release checklist

## 0.1.1

All 26 tests passed on Windows 11 x64 build 26300 and Arch Linux under X11. On Hyprland, 25 passed and the external TinyTask fixture was skipped. Recording, playback and custom shortcuts worked in all three sessions. The active Wayland app also received the shortcuts.

On WCTest, Setup and MSI both passed interactive and silent installation and removal. Windows Search opened TaskCraft and Installed apps showed one entry. Both installers blocked a conflicting 0.1.0 installation. Uninstalling removed settings and kept the test macro and MIDI set. The x64 portable EXE opened. The ARM64 installer payloads matched the ARM64 executable but were not run on ARM64 hardware.

The final AppImage launched on Hyprland. Its executable matched the tarball and the release build. Linux installation and removal ran under a temporary home directory. A physical MIDI controller was not tested.

## 0.1.0

All 26 tests passed on Windows and Arch Linux under X11, including the optional TinyTask fixture. The AppImage played local samples of all three import formats in an X11 terminal. The archive and AppImage contained the same Linux executable. Installation and removal ran under a regular user account on Windows 11 build 26300 and in a separate home directory on Arch Linux. The final AppImage was not tested on Wayland or with a physical MIDI controller.

## Build and test

1. Check the version in both Cargo manifests and lockfiles. Update the changelog, README and release notes.
2. Run `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --release --locked` on each target.
3. For the optional import test, download [anivers-farm.rec](https://github.com/TinyTaskEditor/Tinytask-Macro-Editor/blob/main/fixtures/anivers-farm.rec). Check that `git hash-object` returns `60c548dfe4ca07917f841f00eea5f264e9aff06d`. Set `TASKCRAFT_REC_SAMPLE` to the file path on Windows or X11 and run `cargo test --release --locked tiny_task_external_recording -- --ignored`. This test only reads the file.
4. Run `cargo build --release --locked` after the tests. Keep the two x86_64 builds separate.
5. Test recording and playback in a disposable desktop session. Check F9 and F10 from another window. Import small macros with known output. Test the installer twice and confirm removal leaves saved macros and pad sets intact.

## Packages

- On Windows, use PowerShell 5.1, Node.js, the MSVC x64 and ARM64 build tools and the Rust target `aarch64-pc-windows-msvc`. Run `.\packaging\windows\build.ps1` from the repository root. The script verifies the WiX archive and writes Setup, MSI and portable files for both architectures to `dist/`. Use `-Architecture x64` for an x64 build alone.
- For each architecture, extract the MSI from Setup and compare it with the standalone MSI. Compare the installed executable with the portable EXE. In a Windows VM, test Start search, removal from Installed apps and silent installation. Check that removal deletes the settings file and leaves the user PATH unchanged.
- Linux: download the [x86_64 AppImage runtime](https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64) to `target/runtime-x86_64`. The SHA-256 used for 0.1.0 was `617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46`. Review any runtime change before packaging.
- From the repository root, run `cargo run --manifest-path packaging/Cargo.toml --release --locked -- target/release/taskcraft`. For a cross-build, pass the target-specific executable path. The tool writes the AppImage and tarball to `dist/`.
- Extract each package and compare its executable with the build. Run the AppImage directly. Write SHA-256 hashes for all eight packages and `THIRD-PARTY-NOTICES.md` to `SHA256SUMS.txt`.

## Publish

Merge the reviewed files into main and push the release tag. Upload the eight packages, third-party notices and checksums with the release notes. Download the published files and verify their hashes against the local copies.
