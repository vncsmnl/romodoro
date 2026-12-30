$ErrorActionPreference = 'Stop'

function Assert-Throws([scriptblock] $Action, [string] $Message) {
    try { & $Action | Out-Null } catch { return }
    throw $Message
}

$scriptPath = Join-Path (Join-Path $PSScriptRoot '..') 'Test-Binary.ps1'
$file = Join-Path ([IO.Path]::GetTempPath()) "romodoro-binary-$PID.exe"

try {
    # Minimal header: pointer to "PE" at 0x3C and the Machine field right after it.
    $bytes = [byte[]]::new(256)
    $bytes[0x3C] = 0x80
    $bytes[0x84] = 0x64
    $bytes[0x85] = 0x86
    [IO.File]::WriteAllBytes($file, $bytes)

    & $scriptPath -Path $file -PeArchitecture x64 | Out-Null
    Assert-Throws { & $scriptPath -Path $file -PeArchitecture arm64 } 'wrong architecture must fail'
    Assert-Throws { & $scriptPath -Path $file -MaxBytes 255 } 'oversized file must fail'
    [Text.Encoding]::ASCII.GetBytes('VCRUNTIME140.dll').CopyTo($bytes, 0x90)
    [IO.File]::WriteAllBytes($file, $bytes)
    Assert-Throws { & $scriptPath -Path $file -PeArchitecture x64 } 'dynamic CRT must fail'

    Write-Output 'PASS binary checks'
}
finally {
    Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue
}
