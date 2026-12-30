$ErrorActionPreference = 'Stop'

function Assert-True([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw $Message }
}

function Assert-Throws([scriptblock] $Action, [string] $Message) {
    try { & $Action | Out-Null } catch { return }
    throw $Message
}

$scriptPath = Join-Path (Join-Path $PSScriptRoot '..') 'Get-ReleaseInfo.ps1'
$work = Join-Path ([IO.Path]::GetTempPath()) "romodoro-release-$PID"
New-Item -ItemType Directory -Force -Path $work | Out-Null

try {
    Set-Content -LiteralPath (Join-Path $work 'Cargo.toml') -Value "[package]`nname = `"x`"`nversion = `"1.2.3`"`n`n[dependencies]`nversion = `"9.9.9`""
    $changelog = Join-Path $work 'CHANGELOG.md'
    Set-Content -LiteralPath $changelog -Value "# Changelog`n`n## [Unreleased]`n`n- next`n`n## [1.2.2]`n`n- old"
    $notes = Join-Path $work 'notes.md'

    Assert-Throws { & $scriptPath -Tag 'v1.2.3' -Root $work } 'a tag without its CHANGELOG section must fail'
    Assert-True ((& $scriptPath -AllowUnreleased -NotesPath $notes -Root $work) -eq '1.2.3') 'version'
    Assert-True ((Get-Content -Raw -LiteralPath $notes).Trim() -eq '- next') 'unreleased notes'

    Set-Content -LiteralPath $changelog -Value "## [Unreleased]`n`n## [1.2.3] - 2026-01-01`n`n- shipped`n`n## [1.2.2]`n`n- old"
    Assert-True ((& $scriptPath -Tag 'v1.2.3' -NotesPath $notes -Root $work) -eq '1.2.3') 'tagged version'
    Assert-True ((Get-Content -Raw -LiteralPath $notes).Trim() -eq '- shipped') 'release notes'
    Assert-Throws { & $scriptPath -Tag 'v1.2.4' -Root $work } 'a tag that differs from Cargo.toml must fail'

    # O repositório real precisa passar na validação da execução manual.
    & $scriptPath -AllowUnreleased | Out-Null

    Write-Output 'PASS release info checks'
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
