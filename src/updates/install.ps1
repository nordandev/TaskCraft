# Made by Nordan
$ErrorActionPreference = 'Stop'
$package = $env:TC_PACKAGE
$app = $env:TC_APP
$success = $false
try {
    $parent = Get-Process -Id $env:TC_PROCESS -ErrorAction SilentlyContinue
    if ($parent) { $parent.WaitForExit() }
    $file = [IO.File]::OpenRead($package)
    if ((Get-FileHash -InputStream $file -Algorithm SHA256).Hash -ne $env:TC_HASH) {
        throw 'Update verification failed.'
    }
    if ([IO.Path]::GetExtension($package) -eq '.msi') {
        $argsMsi = '/i ' + [char]34 + $package + [char]34 + ' /passive /norestart'
        $process = Start-Process -FilePath ([Environment]::SystemDirectory + '\msiexec.exe') -ArgumentList $argsMsi -Verb RunAs -Wait -PassThru
    } else {
        $process = Start-Process -FilePath $package -ArgumentList '/passive /norestart LaunchTaskCraft=0' -Wait -PassThru
    }
    $success = $process.ExitCode -eq 0
} finally {
    if ($file) { $file.Dispose() }
    Remove-Item -LiteralPath $package -Force -ErrorAction SilentlyContinue
    try { [IO.Directory]::Delete([IO.Path]::GetDirectoryName($package)) } catch {}
    if ($success) {
        Start-Process -FilePath $app
    } else {
        Start-Process -FilePath $app -ArgumentList '--update-failed'
    }
}
