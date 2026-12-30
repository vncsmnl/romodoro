$ErrorActionPreference = 'Stop'

function Assert-True([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw $Message }
}

$scriptPath = Join-Path (Join-Path $PSScriptRoot '..') 'New-WinGetManifest.ps1'
$work = Join-Path ([IO.Path]::GetTempPath()) "romodoro-winget-$PID"
$output = Join-Path $work 'manifest'
New-Item -ItemType Directory -Force -Path $work | Out-Null

try {
    # Conteúdo diferente por arquitetura, para uma troca de hash ser percebida.
    $installers = @{}
    foreach ($arch in 'x86', 'x64', 'arm64') {
        $installers[$arch] = Join-Path $work "Romodoro-win-$arch-setup.exe"
        Set-Content -LiteralPath $installers[$arch] -Value "installer $arch"
    }

    & $scriptPath -Version '1.2.3' -InstallerX86Path $installers.x86 -InstallerX64Path $installers.x64 `
        -InstallerArm64Path $installers.arm64 -OutputDirectory $output

    $files = @(Get-ChildItem -LiteralPath $output -File)
    Assert-True ($files.Count -eq 4) "expected 4 manifests, got $($files.Count)"
    foreach ($file in $files) {
        $text = Get-Content -Raw -Encoding utf8 -LiteralPath $file.FullName
        Assert-True ($text -match '(?m)^PackageVersion: 1\.2\.3$') "$($file.Name): version"
        Assert-True ($text -notmatch '\{\{[^}]+\}\}') "$($file.Name): unresolved token"
        Assert-True ([IO.File]::ReadAllBytes($file.FullName)[0] -ne 0xEF) "$($file.Name): has a BOM"
    }

    $installer = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path $output 'vncsmnl.Romodoro.installer.yaml')
    foreach ($arch in 'x86', 'x64', 'arm64') {
        $block = [regex]::Match($installer, "(?m)^- Architecture: $arch\r?\n  InstallerUrl: (\S+)\r?\n  InstallerSha256: (\S+)")
        Assert-True $block.Success "${arch}: installer entry not found"
        $url = "https://github.com/vncsmnl/romodoro/releases/download/v1.2.3/Romodoro-win-$arch-setup.exe"
        Assert-True ($block.Groups[1].Value -ceq $url) "${arch}: url $($block.Groups[1].Value)"
        $hash = (Get-FileHash -LiteralPath $installers[$arch] -Algorithm SHA256).Hash
        Assert-True ($block.Groups[2].Value -eq $hash) "${arch}: hash does not match its installer"
    }
    Assert-True ($installer -notmatch 'Dependencies|DotNet') 'installer manifest still depends on .NET'
    foreach ($field in 'MinimumOSVersion:', 'AppsAndFeaturesEntries:', "ProductCode: '{A28F1D55-3B05-4E3C-9F50-6D58C3C8A1D2}_is1'") {
        Assert-True $installer.Contains($field) "installer manifest is missing $field"
    }

    $english = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path $output 'vncsmnl.Romodoro.locale.en-US.yaml')
    Assert-True $english.Contains('ShortDescription: Clock, stopwatch and Pomodoro') 'en-US description is not in English'
    $portuguese = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path $output 'vncsmnl.Romodoro.locale.pt-BR.yaml')
    Assert-True $portuguese.Contains("ShortDescription: Rel$([char]0xF3)gio") 'pt-BR accents were lost'

    if (Get-Command winget -ErrorAction SilentlyContinue) {
        winget validate --manifest $output --disable-interactivity
        Assert-True ($LASTEXITCODE -eq 0) "winget validate failed with $LASTEXITCODE"
    }
    else {
        Write-Output 'SKIP winget validate: winget is not available'
    }

    Write-Output 'PASS WinGet manifest generation'
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
