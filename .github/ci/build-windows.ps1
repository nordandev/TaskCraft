# Made by Nordan
$ErrorActionPreference = 'Stop'
$env:CC_aarch64_pc_windows_msvc = (Get-Command clang-cl.exe).Source
cargo clippy --locked --all-targets --target aarch64-pc-windows-msvc -- -D warnings
if ($LASTEXITCODE) { throw 'ARM64 Clippy failed.' }
$fixture = "$PWD\target\anivers-farm.rec"
curl.exe -fsSL --retry 3 https://raw.githubusercontent.com/TinyTaskEditor/Tinytask-Macro-Editor/main/fixtures/anivers-farm.rec -o $fixture
if ($LASTEXITCODE -or (Get-FileHash $fixture).Hash -ne 'F0034CE78C262DBBDD45DEB677D08845446B5E26774243DAFD52A705FB112026') {
    throw 'TinyTask sample download or checksum failed.'
}
$env:TASKCRAFT_REC_SAMPLE = $fixture
cargo test --release --locked
if ($LASTEXITCODE) { throw 'Release tests failed.' }
cargo test --release --locked tiny_task_external_recording -- --ignored
if ($LASTEXITCODE) { throw 'TinyTask sample import failed.' }
$events = cargo test --locked --target aarch64-pc-windows-msvc --no-run --message-format=json-render-diagnostics |
    ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.profile.test -and $_.executable }
if ($LASTEXITCODE -or @($events).Count -ne 1) { throw 'Expected the ARM64 test executable.' }
Copy-Item -LiteralPath $events.executable -Destination target/arm-tests.exe
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Release build failed.' }
./packaging/windows/build.ps1
foreach ($arch in 'x64','arm64') {
    $msi = Get-Item "dist/TaskCraft-*-$arch.msi"
    $out = "target/inspect-$arch"
    ./target/tools/wix314/dark.exe -nologo -x $out "dist/$($msi.BaseName)-setup.exe" "$out.wxs"
    if ($LASTEXITCODE -or (Get-FileHash "$out/AttachedContainer/$($msi.Name)").Hash -ne (Get-FileHash $msi.FullName).Hash) {
        throw "Setup contains a different MSI for $arch."
    }
}
