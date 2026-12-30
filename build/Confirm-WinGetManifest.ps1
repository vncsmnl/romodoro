# Validates the manifest with winget, installing it from the official module if missing.
# No validation, no release: any failure here stops the run.
[CmdletBinding()]
param([Parameter(Mandatory)][string] $ManifestDirectory)

$ErrorActionPreference = 'Stop'
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    Install-Module -Name Microsoft.WinGet.Client -RequiredVersion 1.30.320 -Repository PSGallery -Scope CurrentUser -Force
    Repair-WinGetPackageManager -AllUsers
    # The winget execution alias lives here and may not be in this process's PATH yet.
    $env:PATH += ";$(Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps')"
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw 'winget is not available; the manifest cannot be validated.'
    }
}
winget validate --manifest $ManifestDirectory --disable-interactivity
if ($LASTEXITCODE -ne 0) { throw "winget validate failed with exit code $LASTEXITCODE" }
