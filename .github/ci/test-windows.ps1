# Made by Nordan
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [ValidateSet('x64','arm64')] [string] $Architecture,
    [Parameter(Mandatory)] [string] $Previous,
    [switch] $Interactive
)
$ErrorActionPreference = 'Stop'
$vm = $env:COMPUTERNAME -eq 'WCTEST' -and (Get-CimInstance Win32_ComputerSystem).Model -eq 'Virtual Machine'
if (!$vm -and !($env:GITHUB_ACTIONS -eq 'true' -and $env:NORDAN_RUNNER -eq 'github-hosted')) {
    throw 'Run installer tests in WCTest or on a GitHub-hosted runner.'
}
if ($Interactive -and !$vm) { throw 'Interactive updates require WCTest.' }
if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString() -ne $Architecture) {
    throw "Expected a native $Architecture runner."
}

function Invoke-Package([string] $Path, [string] $Operation) {
    if ($Path.EndsWith('.msi')) {
        $mode = if ($Operation -eq 'install') { '/i' } else { '/x' }
        $arguments = "$mode ""$Path"" /qn /norestart"
        $Path = "$env:SystemRoot\System32\msiexec.exe"
    } else {
        $arguments = "/$Operation /quiet /norestart LaunchTaskCraft=0"
    }
    $process = Start-Process $Path -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode) { throw "$Operation failed for $Path ($($process.ExitCode))." }
}

function Assert-Installed([string] $Expected, [string] $Portable) {
    if ((Get-Item $exe).VersionInfo.ProductVersion -ne $Expected) { throw "Expected $Expected." }
    if ((Get-FileHash $exe).Hash -ne (Get-FileHash $Portable).Hash) { throw 'Installed binary mismatch.' }
    if (!(Test-Path -LiteralPath $shortcut)) { throw 'Start menu shortcut missing.' }
    $entry = Get-ItemProperty $key
    if ($entry.Version -ne $Expected -or $entry.Executable -ne $exe -or [bool]$entry.Bundle -ne ($suffix -eq '-setup.exe')) {
        throw 'Incorrect installation type or version in the registry.'
    }
}

$exe = "$env:ProgramFiles\TaskCraft\TaskCraft.exe"
$shortcut = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\TaskCraft.lnk"
$key = 'HKLM:\Software\Nordan.TaskCraft'
$settings = "$env:LOCALAPPDATA\dev.nordan.TaskCraft.json"
$old = "$PWD\previous\TaskCraft-$Previous-$Architecture"
$new = "$PWD\dist\TaskCraft-$Version-$Architecture"
foreach ($path in $exe,$shortcut,$settings,$key) {
    if (Test-Path -LiteralPath $path) { throw "Expected a clean runner, found $path." }
}
$work = New-Item -ItemType Directory -Path "$env:TEMP\TaskCraft $([guid]::NewGuid())"
$macro = "$work\example.taskcraft"
$pads = "$work\example.taskpads"
$tape = '{"version":1,"platform":"windows","duration_ms":50,"events":[[0,{"Button":[1,true]}],[50,{"Button":[1,false]}]]}'
[IO.File]::WriteAllText($macro, $tape)
[IO.File]::WriteAllText($pads, '[1,[{"pad":{"channel":1,"number":44,"cc":false},"name":"One","tape":' + $tape + '}]]')
$files = Get-FileHash -LiteralPath $macro,$pads
$preferences = '{"dark":false,"check_updates":false,"auto_trim":false,"keys":[{"vk":119,"mods":0},{"vk":120,"mods":0},{"vk":121,"mods":0},{"vk":79,"mods":2},{"vk":83,"mods":2},{"vk":27,"mods":0}]}'

# Exercise the packaged executable without requiring an interactive desktop.
[IO.File]::WriteAllText($settings, $preferences)
$portable = Start-Process "$new-portable.exe" -ArgumentList '--purge-data' -PassThru -Wait -WindowStyle Hidden
if ($portable.ExitCode -or (Test-Path $settings)) { throw 'Portable failed to clear test preferences.' }
Write-Host "PASS Portable $Architecture"
foreach ($suffix in '.msi','-setup.exe') {
    Invoke-Package "$old$suffix" install
    Assert-Installed $Previous "$old-portable.exe"
    [IO.File]::WriteAllText($settings, $preferences)
    if ($Interactive) {
        # The updater restarts the GUI. Only WCTest has an interactive user.
        $folder = New-Item -ItemType Directory -Path "$work\update"
        $env:TC_PACKAGE = "$folder\new$suffix"
        Copy-Item "$new$suffix" $env:TC_PACKAGE
        $env:TC_HASH = (Get-FileHash $env:TC_PACKAGE).Hash
        $env:TC_PROCESS = 2147483640
        $env:TC_APP = $exe
        & .\src\updates\install.ps1
        $deadline = (Get-Date).AddSeconds(90)
        do {
            Start-Sleep -Milliseconds 300
            $app = Get-Process TaskCraft -ErrorAction SilentlyContinue | Where-Object {
                $_.Path -eq $exe -and $_.MainWindowHandle -ne [IntPtr]::Zero -and $_.Responding
            }
        } until ($app -or (Get-Date) -gt $deadline)
        if (!$app) { throw 'TaskCraft did not restart after the update.' }
        # The window can appear before Iced starts processing close requests.
        do {
            $app.Refresh()
            if (!$app.HasExited) { [void]$app.CloseMainWindow() }
        } until ($app.WaitForExit(3000) -or (Get-Date) -gt $deadline)
        if (!$app.HasExited) { throw 'TaskCraft did not close.' }
    } else {
        Invoke-Package "$new$suffix" install
    }
    Assert-Installed $Version "$new-portable.exe"
    if ([IO.File]::ReadAllText($settings) -cne $preferences) { throw 'Upgrade changed preferences.' }
    foreach ($file in $files) {
        if ((Get-FileHash $file.Path).Hash -ne $file.Hash) { throw "Upgrade changed $($file.Path)." }
    }
    Invoke-Package "$new$suffix" uninstall
    foreach ($path in $exe,$shortcut,$settings,$key) {
        if (Test-Path -LiteralPath $path) { throw "Uninstall left $path." }
    }
    foreach ($file in $files) {
        if ((Get-FileHash $file.Path).Hash -ne $file.Hash) { throw "Uninstall changed $($file.Path)." }
    }
    Write-Host "PASS $suffix $Architecture $Previous -> $Version and uninstall"
}
