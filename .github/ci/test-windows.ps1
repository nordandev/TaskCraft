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
$native = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture
if ($null -eq $native) {
    # Windows PowerShell 5.1 can expose RuntimeInformation without OSArchitecture.
    $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
    if ($cpu.AddressWidth -eq 64) {
        $native = switch ($cpu.Architecture) { 9 { 'x64' } 12 { 'arm64' } }
    }
}
if ([string]$native -ne $Architecture) {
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

function Wait-TaskCraftWindow {
    $deadline = (Get-Date).AddSeconds(90)
    do {
        Start-Sleep -Milliseconds 300
        $window = Get-Process TaskCraft -ErrorAction SilentlyContinue | Where-Object {
            $_.Path -eq $exe -and $_.MainWindowTitle -eq 'TaskCraft' -and $_.Responding
        }
    } until ($window -or (Get-Date) -gt $deadline)
    if (!$window) { throw 'TaskCraft did not open a responsive recorder window.' }
    return $window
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

$installDir = "$env:ProgramFiles\TaskCraft"
$exe = "$installDir\TaskCraft.exe"
$shortcut = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\TaskCraft.lnk"
$key = 'HKLM:\Software\Nordan.TaskCraft'
$settings = "$env:LOCALAPPDATA\dev.nordan.TaskCraft.json"
$old = "$PWD\previous\TaskCraft-$Previous-$Architecture"
$new = "$PWD\dist\TaskCraft-$Version-$Architecture"
foreach ($path in $installDir,$shortcut,$settings,$key) {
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
        $app = Wait-TaskCraftWindow
        $deadline = (Get-Date).AddSeconds(90)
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
    if ($Interactive) {
        # Reproduce the Start shortcut's working directory during removal.
        Start-Process -FilePath $exe -WorkingDirectory $installDir
        $app = Wait-TaskCraftWindow
    }
    try {
        Invoke-Package "$new$suffix" uninstall
        foreach ($path in $installDir,$shortcut,$settings,$key) {
            if (Test-Path -LiteralPath $path) { throw "Uninstall left $path." }
        }
    } finally {
        if ($Interactive -and !$app.HasExited) {
            $app.Refresh()
            [void]$app.CloseMainWindow()
            if (!$app.WaitForExit(10000)) { throw 'TaskCraft did not close after uninstall.' }
        }
    }
    foreach ($file in $files) {
        if ((Get-FileHash $file.Path).Hash -ne $file.Hash) { throw "Uninstall changed $($file.Path)." }
    }
    Write-Host "PASS $suffix $Architecture $Previous -> $Version and uninstall"
}
