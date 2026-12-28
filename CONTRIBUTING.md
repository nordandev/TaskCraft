<!-- Made by Nordan -->
# Contributing to TaskCraft

If you fix a reported bug, send a pull request on GitHub. TaskCraft builds for Windows and for Linux under X11 or Wayland. See the [release checklist](docs/RELEASE-CHECKLIST.md) for Windows and Linux packaging instructions.

Follow the [code of conduct](CODE_OF_CONDUCT.md). See the [accessibility statement](ACCESSIBILITY.md) for known limitations and how to report a barrier. Report vulnerabilities privately as described in the [security policy](SECURITY.md).

You need a recent stable Rust toolchain, because the crate uses edition 2024. On Linux, the `midir` crate also needs the ALSA development headers and `pkg-config`. On Windows, use the MSVC toolchain with the Visual Studio build tools. `.cargo/config.toml` links the C runtime statically there, so the exe runs without `VCRUNTIME140.dll`.

## Build commands

```bash
cargo build --release --locked
```

The binary is `target/release/taskcraft.exe` on Windows and `target/release/taskcraft` on Linux. `build.rs` renders the window and taskbar icons from `assets/Bielik.svg` during the build.

## Checks before a pull request

```bash
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Each run checks the code for the current target. If your change touches `src/linux.rs`, `src/x11.rs`, `src/wayland.rs`, `src/wayland_input.rs`, `src/kwin.rs` or `src/updates/linux.rs`, run the checks on Linux. If it touches `src/windows.rs` or `src/updates/windows.rs`, run them on Windows. Say in the pull request where you ran them and where you did not.

Format only the lines you changed. The repository has no `rustfmt.toml`.

## Tests

Keep automated tests independent of the desktop. They should never send keyboard or mouse input, register global shortcuts, open input devices or make network requests. Write test files in a temporary directory.

The [release checklist](docs/RELEASE-CHECKLIST.md#build-and-test) explains how to run the optional TinyTask import test on Windows or X11. The [shortcut table](README.md#shortcuts) lists the defaults.

Recording and playback on a real desktop are tested by hand. Describe in the pull request what you recorded, where you played it back (Windows build, or Linux distribution with X11 or the Wayland compositor) and what happened.

## Pull requests

Keep one change per pull request. If the change touches the `.taskcraft` format, say whether files saved by the previous code still open.

TaskCraft collects no telemetry. Its only network requests are the startup update check and verified release asset download from GitHub, which users can turn off in Settings > Auto-update > Save. See [PRIVACY.md](PRIVACY.md) for the network, redirect and local storage rules. Document any new files or registry keys in the pull request and remove them on uninstall. Keep user macros and MIDI sets intact.

Do not attach `.taskcraft` files with real typing to issues or pull requests. The file stores every keystroke in plain JSON. Record a short sample with test text instead. MIDI mappings also store keystrokes as plain text, so share them only with test keys.

## Current support

We no longer add features to TaskCraft. Updates address only security issues and reported bugs. We still review [bug reports and pull requests](README.md#current-support).
