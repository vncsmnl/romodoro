[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9]+\.[0-9]+\.[0-9]+$')]
    [string] $Version,
    [string] $Repository = 'vncsmnl/romodoro',
    [Parameter(Mandatory)][string] $InstallerX86Path,
    [Parameter(Mandatory)][string] $InstallerX64Path,
    [Parameter(Mandatory)][string] $InstallerArm64Path,
    [Parameter(Mandatory)][string] $OutputDirectory
)

$ErrorActionPreference = 'Stop'

$tokens = @{ '{{VERSION}}' = $Version }
foreach ($installer in @(
    @{ Key = 'X86'; Path = $InstallerX86Path }
    @{ Key = 'X64'; Path = $InstallerX64Path }
    @{ Key = 'ARM64'; Path = $InstallerArm64Path }
)) {
    if (-not (Test-Path -LiteralPath $installer.Path -PathType Leaf)) { throw "Installer not found: $($installer.Path)" }
    $file = Get-Item -LiteralPath $installer.Path
    if ($file.Extension -ne '.exe') { throw "Installer must be an EXE: $($installer.Path)" }
    $tokens["{{URL_$($installer.Key)}}"] = "https://github.com/$Repository/releases/download/v$Version/$($file.Name)"
    # winget-pkgs uses the hash in uppercase.
    $tokens["{{SHA256_$($installer.Key)}}"] = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
}

$output = (New-Item -ItemType Directory -Force -Path $OutputDirectory).FullName
$templates = Join-Path (Join-Path (Join-Path $PSScriptRoot '..') 'packaging') 'winget'
# UTF-8 without BOM on both ends: Windows PowerShell 5.1 would break the accents.
$utf8 = [Text.UTF8Encoding]::new($false)
foreach ($template in Get-ChildItem -LiteralPath $templates -Filter '*.template') {
    $content = [IO.File]::ReadAllText($template.FullName, $utf8)
    foreach ($token in $tokens.Keys) { $content = $content.Replace($token, $tokens[$token]) }
    if ($content -match '\{\{[^}]+\}\}') { throw "Unresolved manifest token in $($template.Name)" }
    [IO.File]::WriteAllText((Join-Path $output ($template.Name -replace '\.template$', '')), $content, $utf8)
}
