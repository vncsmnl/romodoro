# Roda todos os testes de empacotamento e release (PowerShell 7).
$ErrorActionPreference = 'Stop'
foreach ($test in Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'tests') -Filter '*.Tests.ps1') {
    & $test.FullName
}
& (Join-Path (Join-Path (Join-Path $PSScriptRoot '..') 'installer') 'tests/Verify-Installer.ps1')
