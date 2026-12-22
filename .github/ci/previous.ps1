# Made by Nordan
param(
    [Parameter(Mandatory)] [ValidateSet('TaskCraft','WindowCraft')] [string] $App,
    [Parameter(Mandatory)] [version] $Version,
    [Parameter(Mandatory)] [ValidateSet('x64','arm64','linux-x86_64')] [string] $Architecture
)
$ErrorActionPreference = 'Stop'
$headers = @{ Accept = 'application/vnd.github+json' }
if ($env:GH_TOKEN) { $headers.Authorization = "Bearer $env:GH_TOKEN" }
$releases = Invoke-RestMethod "https://api.github.com/repos/nordandev/$App/releases?per_page=100" -Headers $headers
$prefix = if ($App -eq 'WindowCraft') { 'v' } else { '' }
$release = $releases | Where-Object {
    !$_.draft -and !$_.prerelease -and $_.tag_name -cmatch "^$prefix\d+\.\d+\.\d+$" -and
        [version]$_.tag_name.TrimStart('v') -lt $Version
} | Sort-Object { [version]$_.tag_name.TrimStart('v') } -Descending | Select-Object -First 1
if (!$release) { throw "No stable release before $Version." }
$previous = $release.tag_name.TrimStart('v')
New-Item -ItemType Directory -Path previous -Force | Out-Null
$suffixes = if ($Architecture -eq 'linux-x86_64') { '.tar.gz','.AppImage' } else { '.msi','-setup.exe','-portable.exe' }
$curl = (Get-Command curl -CommandType Application | Select-Object -First 1).Source
foreach ($suffix in $suffixes) {
    $name = "$App-$previous-$Architecture$suffix"
    $asset = @($release.assets | Where-Object name -CEQ $name)
    if ($asset.Count -ne 1 -or $asset[0].digest -notmatch '^sha256:[a-f0-9]{64}$') {
        throw "Missing or ambiguous asset or digest for $name."
    }
    $path = "previous/$name"
    & $curl -fsSL --retry 3 --proto '=https' $asset[0].browser_download_url -o $path
    if ($LASTEXITCODE -or "sha256:$((Get-FileHash $path).Hash)" -ne $asset[0].digest) {
        throw "Download or checksum failed for $name."
    }
}
Write-Host "Verified $App $previous $Architecture"
"previous=$previous" >> $env:GITHUB_OUTPUT
