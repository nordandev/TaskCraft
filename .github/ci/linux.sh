#!/usr/bin/env bash
# Made by Nordan
set -euo pipefail

cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --release --locked
XDG_SESSION_TYPE=wayland cargo test --release --locked
export TASKCRAFT_REC_SAMPLE="$PWD/target/anivers-farm.rec"
curl -fsSL --retry 3 https://raw.githubusercontent.com/TinyTaskEditor/Tinytask-Macro-Editor/main/fixtures/anivers-farm.rec -o "$TASKCRAFT_REC_SAMPLE"
echo "f0034ce78c262dbbdd45deb677d08845446b5e26774243dafd52a705fb112026  $TASKCRAFT_REC_SAMPLE" | sha256sum --strict -c -
cargo test --release --locked tiny_task_external_recording -- --ignored
cargo build --release --locked
version=$(cargo metadata --locked --no-deps --format-version 1 | jq -er '.packages[0].version')
base="TaskCraft-$version-linux-x86_64"
curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o target/runtime-x86_64
echo '617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  target/runtime-x86_64' | sha256sum -c -
cargo run --manifest-path packaging/Cargo.toml --release --locked -- target/release/taskcraft
chmod +x "dist/$base.AppImage"
tar -xzf "previous/TaskCraft-$PREVIOUS-linux-x86_64.tar.gz" -C previous taskcraft
cargo test --release --locked packaged_linux_updates -- --ignored
(
    cd dist
    sha256sum "$base.AppImage" "$base.tar.gz" > linux.sha256
)
root=$PWD
work=$(mktemp -d)
cd "$work"
tar -xzf "$root/dist/$base.tar.gz"
"$root/dist/$base.AppImage" --appimage-extract >/dev/null
for binary in ./taskcraft ./squashfs-root/AppRun; do
    cmp "$binary" "$root/target/release/taskcraft"
    export HOME
    HOME=$(mktemp -d)
    export XDG_DATA_HOME="$HOME/.local/share" XDG_CONFIG_HOME="$HOME/.config"
    "$binary" --install
    installed="$HOME/.local/bin/taskcraft"
    desktop="$XDG_DATA_HOME/applications/dev.nordan.TaskCraft.desktop"
    icon="$XDG_DATA_HOME/icons/hicolor/scalable/apps/dev.nordan.TaskCraft.svg"
    cmp "$binary" "$installed"
    test -x "$installed"
    test -s "$desktop"
    test -s "$icon"
    mkdir -p "$XDG_CONFIG_HOME"
    settings="$XDG_CONFIG_HOME/dev.nordan.TaskCraft.json"
    echo '{}' > "$settings"
    echo macro > "$HOME/demo.taskcraft"
    echo pads > "$HOME/demo.taskpads"
    sha256sum "$HOME/demo.taskcraft" "$HOME/demo.taskpads" > saved.sha256
    "$installed" --uninstall
    for path in "$installed" "$desktop" "$icon" "$settings"; do test ! -e "$path"; done
    sha256sum -c saved.sha256
done
