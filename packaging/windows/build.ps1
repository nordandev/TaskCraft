# Made by Nordan
[CmdletBinding()]
param(
    [ValidateSet('x64','arm64')] [string[]] $Architecture = @('x64','arm64'),
    [string] $WixArchive
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dist = Join-Path $root 'dist'
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$target = [IO.Path]::GetFullPath($target)
$tools = Join-Path $target 'tools'
$wix = Join-Path $tools 'wix314'
$hash = '6AC824E1642D6F7277D0ED7EA09411A508F6116BA6FAE0AA5F2C7DAA2FF43D31'
New-Item -ItemType Directory -Force $tools,$dist | Out-Null
if (!$WixArchive) {
    $WixArchive = Join-Path $tools 'wix314-binaries.zip'
    if (!(Test-Path -LiteralPath $WixArchive)) {
        Invoke-WebRequest -UseBasicParsing -OutFile $WixArchive -Uri 'https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip'
    }
}
if ((Get-FileHash -LiteralPath $WixArchive).Hash -ne $hash) { throw 'WiX archive checksum mismatch.' }
Expand-Archive -LiteralPath $WixArchive -DestinationPath $wix -Force

function Invoke-WixTool([string]$name, [string[]]$arguments) {
    & (Join-Path $wix $name) -nologo @arguments
    if ($LASTEXITCODE) { throw "$name failed with exit code $LASTEXITCODE." }
}

Add-Type -AssemblyName System.Drawing
function Write-InstallerArtwork([string]$icon, [string]$work) {
    Copy-Item -LiteralPath $icon -Destination "$work\taskcraft.ico" -Force
    $bytes = [IO.File]::ReadAllBytes($icon)
    $frames = @{}
    for ($i=0; $i -lt [BitConverter]::ToUInt16($bytes,4); $i++) {
        $base = 6 + 16 * $i
        $length = [BitConverter]::ToInt32($bytes, $base + 8)
        $offset = [BitConverter]::ToInt32($bytes, $base + 12)
        $frames[[int]$bytes[$base]] = [byte[]]$bytes[$offset..($offset+$length-1)]
    }
    [IO.File]::WriteAllBytes("$work\logo.png", $frames[64])
    foreach ($spec in @(@('banner',58,441,6,46),@('dialog',312,12,94,148))) {
        $name,$height,$x,$y,$size = $spec
        $stream = [IO.MemoryStream]::new($frames[0])
        $logo = [Drawing.Image]::FromStream($stream)
        $canvas = [Drawing.Bitmap]::new(493,$height,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
        $graphics = [Drawing.Graphics]::FromImage($canvas)
        try {
            $graphics.Clear([Drawing.Color]::White)
            $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.DrawImage($logo,$x,$y,$size,$size)
            $canvas.Save("$work\$name.bmp",[Drawing.Imaging.ImageFormat]::Bmp)
        } finally {
            $graphics.Dispose()
            $canvas.Dispose()
            $logo.Dispose()
            $stream.Dispose()
        }
    }
}

Push-Location $root
try {
    $package = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).packages[0]
    $version = $package.version
    if (!$version -or $package.name -ne 'taskcraft') { throw 'Expected TaskCraft package metadata.' }
    $notices = Join-Path $dist 'THIRD-PARTY-NOTICES.md'
    node "$PSScriptRoot\notices.mjs" $notices
    if ($LASTEXITCODE) { throw 'Cannot generate third-party notices.' }
    $license = (Get-Content LICENSE -Raw).Replace('\','\\').Replace('{','\{').Replace('}','\}')
    $body = ($license -replace '\r?\n\r?\n', '\par\par ') -replace '\r?\n', ' '
    foreach ($arch in $Architecture) {
        $work = Join-Path $target "package\$version\$arch"
        New-Item -ItemType Directory -Force $work | Out-Null
        $build = @('build','--release','--locked','--message-format=json-render-diagnostics')
        if ($arch -eq 'arm64') { $build += @('--target','aarch64-pc-windows-msvc') }
        $events = cargo @build | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.package_id -eq $package.id }
        if ($LASTEXITCODE) { throw "Cargo build failed for $arch." }
        $binary = ($events | Where-Object executable).executable
        $out = ($events | Where-Object reason -eq 'build-script-executed').out_dir
        if (!$binary -or !$out) { throw 'Missing executable or build output.' }
        $pe = [IO.File]::ReadAllBytes($binary)
        $machine = [BitConverter]::ToUInt16($pe, [BitConverter]::ToInt32($pe,60)+4)
        $expected = if ($arch -eq 'x64') { 0x8664 } else { 0xaa64 }
        if ($machine -ne $expected) { throw "Wrong architecture for $arch." }
        Write-InstallerArtwork "$out\taskcraft.ico" $work
        "{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\fs18 $body}" | Set-Content "$work\license.rtf" -Encoding ascii
        $stem = Join-Path $dist "TaskCraft-$version-$arch"
        $defines = @("-dVersion=$version","-dPlatform=$arch","-dBinary=$binary","-dRoot=$root",
            "-dWork=$work","-dSource=$PSScriptRoot","-dProjectUrl=$($package.repository)","-dNotices=$notices")
        $common = @('-ext','WixUtilExtension')
        $ui = $common + @('-ext','WixUIExtension')
        $bal = $common + @('-ext','WixBalExtension')
        Invoke-WixTool 'candle.exe' ($ui + $defines + @('-arch',$arch,'-out',"$work\app.wixobj","$PSScriptRoot\taskcraft.wxs"))
        Invoke-WixTool 'light.exe' ($ui + @('-spdb','-sice:ICE43','-sice:ICE57','-out',"$stem.msi","$work\app.wixobj"))
        Invoke-WixTool 'candle.exe' ($bal + $defines + @("-dMsi=$stem.msi",'-out',"$work\bundle.wixobj","$PSScriptRoot\bundle.wxs"))
        Invoke-WixTool 'light.exe' ($bal + @('-spdb','-out',"$stem-setup.exe","$work\bundle.wixobj"))
        Copy-Item -LiteralPath $binary -Destination "$stem-portable.exe" -Force
    }
    Get-ChildItem -LiteralPath $dist -File | Where-Object {
        $_.Name -like "TaskCraft-$version-*" -or $_.Name -eq 'THIRD-PARTY-NOTICES.md'
    } | Sort-Object Name | ForEach-Object {
        '{0}  {1}' -f (Get-FileHash $_.FullName).Hash.ToLowerInvariant(), $_.Name
    } | Set-Content (Join-Path $dist 'SHA256SUMS.txt') -Encoding ascii
} finally {
    Pop-Location
}
