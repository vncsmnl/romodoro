# Valida o manifesto com o winget, instalando-o pelo módulo oficial se faltar.
# Sem validação não há release: qualquer falha aqui interrompe a execução.
[CmdletBinding()]
param([Parameter(Mandatory)][string] $ManifestDirectory)

$ErrorActionPreference = 'Stop'
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
    Install-Module -Name Microsoft.WinGet.Client -RequiredVersion 1.30.320 -Repository PSGallery -Scope CurrentUser -Force
    Repair-WinGetPackageManager -AllUsers
    # O atalho de execução do winget fica aqui e pode ainda não estar no PATH deste processo.
    $env:PATH += ";$(Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps')"
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw 'winget is not available; the manifest cannot be validated.'
    }
}
winget validate --manifest $ManifestDirectory --disable-interactivity
if ($LASTEXITCODE -ne 0) { throw "winget validate failed with exit code $LASTEXITCODE" }
