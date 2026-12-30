# Compiles the Windows installer and writes its SHA-256. Returns the path of the installer.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('x86', 'x64', 'arm64')][string] $Architecture,
    [Parameter(Mandatory)][string] $ExePath,
    [Parameter(Mandatory)][string] $Version,
    [Parameter(Mandatory)][string] $OutputDirectory
)

$ErrorActionPreference = 'Stop'
$iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (-not (Test-Path -LiteralPath $iscc)) { $iscc = (Get-Command iscc.exe).Source }

$exe = (Resolve-Path -LiteralPath $ExePath).Path
$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
$script = Join-Path (Join-Path (Join-Path $PSScriptRoot '..') 'installer') 'Romodoro.iss'
& $iscc /Qp "/DAppVersion=$Version" "/DArchitecture=$Architecture" "/DSourceExe=$exe" "/DOutputDir=$output" $script | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }

$installer = Join-Path $output "Romodoro-win-$Architecture-setup.exe"
$hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
Set-Content -LiteralPath "$installer.sha256" -Value "$hash  $(Split-Path -Leaf $installer)"
$installer
