<!-- Made by Nordan -->
# Contributing to TaskCraft

Send changes as GitHub pull requests. TaskCraft builds for Windows and for Linux under X11 or Wayland. See the [release checklist](docs/RELEASE-CHECKLIST.md) for Windows and Linux packaging instructions.

You need a recent stable Rust toolchain, because the crate uses edition 2024. On Linux, the `midir` crate also needs the ALSA development headers and `pkg-config`. On Windows, use the MSVC toolchain with the Visual Studio build tools. `.cargo/config.toml` links the C runtime statically there, so the exe runs without `VCRUNTIME140.dll`.

## Build

```bash
cargo build --release --locked
```

The binary is `target/release/taskcraft.exe` on Windows and `target/release/taskcraft` on Linux. `build.rs` renders the window and taskbar icons from `assets/Bielik.svg` during the build.

## Checks

Run these before you open a pull request.

```bash
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

The platform code is behind `cfg` attributes, so each run checks only the system you build on. If your change touches `src/linux.rs`, `src/x11.rs`, `src/wayland.rs` or `src/wayland_input.rs`, run the checks on Linux. If it touches `src/windows.rs`, run them on Windows. Say in the pull request where you ran them and where you did not.

Format only the lines you changed. The repository has no `rustfmt.toml`.

## Tests

Tests do not send keyboard or mouse input, register global shortcuts or open input devices. They cover the parts that work without a desktop. That means the `.taskcraft` format and its checks in `src/tape.rs`, macro imports in `src/import/`, playback timing and released keys in `src/engine.rs`, app state in `src/main.rs`, the `evdev` event decoding in `src/wayland_input.rs`, coordinate math in `src/windows.rs`, the embedded icons and a headless layout check of the window. File tests write only inside a temporary directory. Keep new tests within these limits.

Recording and playback on a real desktop are tested by hand. Describe in the pull request what you recorded, where you played it back (Windows build, or Linux distribution with X11 or the Wayland compositor) and what happened.

## Pull requests

Keep one change per pull request. If the change touches the `.taskcraft` format, say whether files saved by the previous code still open.

TaskCraft runs offline and collects no telemetry. It saves preferences locally. Document any new files or registry keys in the pull request and remove them on uninstall. Keep user macros and MIDI sets intact.

Do not attach `.taskcraft` files with real typing to issues or pull requests. The file stores every keystroke in plain JSON. Record a short sample with test text instead. MIDI mappings also store keystrokes as plain text, so share them only with test keys.
