<!-- Made by Nordan -->
# TaskCraft release checklist

## 0.1.0

All 26 tests passed on Windows and Arch Linux under X11, including the optional TinyTask fixture. The AppImage played local samples of all three import formats in an X11 terminal. The archive and AppImage contained the same Linux executable. Installation and removal ran under a regular user account on Windows 11 build 26300 and in a separate home directory on Arch Linux. The final AppImage was not tested on Wayland or with a physical MIDI controller.

## Build and test

1. Check the version in both Cargo manifests and lockfiles. Update the changelog, README and release notes.
2. Run `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --release --locked` on each target.
3. For the optional import test, download [anivers-farm.rec](https://github.com/TinyTaskEditor/Tinytask-Macro-Editor/blob/main/fixtures/anivers-farm.rec). Check that `git hash-object` returns `60c548dfe4ca07917f841f00eea5f264e9aff06d`. Set `TASKCRAFT_REC_SAMPLE` to the file path on Windows or X11 and run `cargo test --release --locked tiny_task_external_recording -- --ignored`. This test only reads the file.
4. Run `cargo build --release --locked` after the tests. Keep the two x86_64 builds separate.
5. Test recording and playback in a disposable desktop session. Check F9 and F10 from another window. Import small macros with known output. Test the installer twice and confirm removal leaves saved macros and pad sets intact.

## Packages

- Windows: zip `taskcraft.exe`, `LICENSE`, `assets/fonts/JetBrainsMono-OFL.txt` and `assets/fonts/NerdFonts-LICENSE.txt` at the archive root.
- Linux: download the [x86_64 AppImage runtime](https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64) to `target/runtime-x86_64`. The SHA-256 used for 0.1.0 was `617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46`. Review any runtime change before packaging.
- From the repository root, run `cargo run --manifest-path packaging/Cargo.toml --release --locked -- target/release/taskcraft`. For a cross-build, pass the target-specific executable path. The tool writes the AppImage and tarball to `dist/`.
- Extract each package and compare its executable with the build. Run the AppImage directly. Write the three SHA-256 hashes and filenames to `SHA256SUMS.txt`.

## Publish

Commit the reviewed files on main and push the release tag. Upload the three packages, checksums and release notes. Download the published files and verify their hashes against the local copies.
