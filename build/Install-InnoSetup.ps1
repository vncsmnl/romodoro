# Installs Inno Setup on the CI runner when the image does not have it.
# Pinned version; the Chocolatey package checks the SHA-256 of the embedded installer.
$ErrorActionPreference = 'Stop'
$iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (Test-Path -LiteralPath $iscc) { return }
choco install innosetup --version=6.7.1 --no-progress --yes
if ($LASTEXITCODE -ne 0) { throw "choco install innosetup failed with exit code $LASTEXITCODE" }
if (-not (Test-Path -LiteralPath $iscc)) { throw "ISCC.exe not found after installation: $iscc" }
