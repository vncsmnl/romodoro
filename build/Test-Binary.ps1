# Checks the executable: maximum size and, on Windows, architecture and static CRT.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string] $Path,
    [ValidateSet('x86', 'x64', 'arm64')][string] $PeArchitecture,
    [long] $MaxBytes = 10MB
)

$ErrorActionPreference = 'Stop'
$file = Get-Item -LiteralPath $Path
if ($file.Length -gt $MaxBytes) { throw "$($file.Name) has $($file.Length) bytes; the limit is $MaxBytes." }

if ($PeArchitecture) {
    $bytes = [IO.File]::ReadAllBytes($file.FullName)
    $machine = [BitConverter]::ToUInt16($bytes, [BitConverter]::ToInt32($bytes, 0x3C) + 4)
    $expected = @{ x86 = 0x014C; x64 = 0x8664; arm64 = 0xAA64 }[$PeArchitecture]
    if ($machine -ne $expected) { throw ('{0} is not {1}: PE machine 0x{2:X4}.' -f $file.Name, $PeArchitecture, $machine) }
    if ([Text.Encoding]::ASCII.GetString($bytes) -match '(?i)vcruntime\d+(_\d+)?\.dll') {
        throw "$($file.Name) imports the Visual C++ runtime."
    }
}
Write-Output "PASS $($file.Name): $($file.Length) bytes"
