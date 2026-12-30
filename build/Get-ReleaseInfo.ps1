# Lê a versão do Cargo.toml, confere a tag e extrai as notas do CHANGELOG.md.
[CmdletBinding()]
param(
    # Vazio quando não há tag (execução manual).
    [string] $Tag,
    # Aceita a seção [Unreleased] quando ainda não existe a da versão.
    [switch] $AllowUnreleased,
    [string] $NotesPath,
    [string] $Root = (Join-Path $PSScriptRoot '..')
)

$ErrorActionPreference = 'Stop'

$package = [regex]::Match(
    (Get-Content -Raw -LiteralPath (Join-Path $Root 'Cargo.toml')),
    '(?ms)^\[package\]\r?\n(.*?)(?=^\[|\z)').Groups[1].Value
$version = [regex]::Match($package, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"').Groups[1].Value
if (-not $version) { throw 'Cargo.toml has no MAJOR.MINOR.PATCH version in [package].' }
if ($Tag -and $Tag -cne "v$version") { throw "Tag '$Tag' does not match the Cargo.toml version $version." }

$changelog = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path $Root 'CHANGELOG.md')
$headings = @([regex]::Escape($version))
if ($AllowUnreleased) { $headings += 'Unreleased' }

$notes = $null
foreach ($heading in $headings) {
    $section = [regex]::Match($changelog, "(?ms)^## \[$heading\][^\r\n]*\r?\n(.*?)(?=^## \[|\z)")
    if ($section.Success -and $section.Groups[1].Value.Trim()) {
        $notes = $section.Groups[1].Value.Trim()
        break
    }
}
if (-not $notes) { throw "CHANGELOG.md has no section with content for $version." }

if ($NotesPath) {
    [IO.File]::WriteAllText($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($NotesPath), "$notes`n")
}
$version
