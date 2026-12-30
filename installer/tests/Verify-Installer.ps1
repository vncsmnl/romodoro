# Sem parâmetros: confere o roteiro do Inno Setup (roda em qualquer máquina).
# Com -InstallerPath: instala o instalador real, confere o resultado e desinstala.
# Essa parte exige administrador e uma máquina descartável (CI=true ou -DisposableMachine)
# sem nenhum vestígio do Romodoro.
[CmdletBinding()]
param(
    [string] $InstallerPath,
    [string] $ExePath,
    [string] $Version,
    [ValidateSet('x86', 'x64', 'arm64')][string] $Architecture = 'x64',
    [long] $MaxBytes = 10MB,
    [switch] $DisposableMachine
)

$ErrorActionPreference = 'Stop'

function Assert-True([bool] $Condition, [string] $Message) {
    if (-not $Condition) { throw $Message }
}

# Lista própria, independente do roteiro, do que as versões 0.3.0 e 0.4.0 instalavam.
$legacy = @(
    'Avalonia.Base.dll', 'Avalonia.Controls.dll', 'Avalonia.DesignerSupport.dll', 'Avalonia.Desktop.dll',
    'Avalonia.Dialogs.dll', 'Avalonia.Fonts.Inter.dll', 'Avalonia.FreeDesktop.AtSpi.dll', 'Avalonia.FreeDesktop.dll',
    'Avalonia.HarfBuzz.dll', 'Avalonia.Markup.Xaml.dll', 'Avalonia.Markup.dll', 'Avalonia.Metal.dll',
    'Avalonia.MicroCom.dll', 'Avalonia.Native.dll', 'Avalonia.OpenGL.dll', 'Avalonia.Remote.Protocol.dll',
    'Avalonia.Skia.dll', 'Avalonia.Themes.Fluent.dll', 'Avalonia.Vulkan.dll', 'Avalonia.Win32.Automation.dll',
    'Avalonia.Win32.dll', 'Avalonia.X11.dll', 'Avalonia.dll', 'HarfBuzzSharp.dll', 'MicroCom.Runtime.dll',
    'Romodoro.deps.json', 'Romodoro.dll', 'Romodoro.runtimeconfig.json', 'SkiaSharp.dll', 'Tmds.DBus.Protocol.dll',
    'av_libglesv2.dll', 'libHarfBuzzSharp.dll', 'libHarfBuzzSharp.pdb', 'libSkiaSharp.dll', 'libSkiaSharp.pdb'
)

$script = Get-Content -Raw -Encoding utf8 -LiteralPath (Join-Path (Join-Path $PSScriptRoot '..') 'Romodoro.iss')
foreach ($required in @(
    'AppId={{A28F1D55-3B05-4E3C-9F50-6D58C3C8A1D2}',
    'PrivilegesRequired=admin',
    'AppUserModelID: "vncsmnl.Romodoro"',
    'DestName: "Romodoro.exe"',
    'skipifsilent',
    'Root: HKCU; Subkey: "Software\Classes\AppUserModelId\vncsmnl.Romodoro"; Flags: dontcreatekey uninsdeletekey',
    'Type: files; Name: "{localappdata}\Romodoro\toast-icon.png"'
)) {
    Assert-True $script.Contains($required) "Installer script is missing: $required"
}
# Cada diretiva no ramo da sua arquitetura. O x86 mantém o modo de 64 bits usado até a 0.4.0.
$architectures = [ordered]@{
    x64   = 'ArchitecturesAllowed=x64compatible', 'ArchitecturesInstallIn64BitMode=x64compatible'
    arm64 = 'ArchitecturesAllowed=arm64', 'ArchitecturesInstallIn64BitMode=arm64'
    x86   = 'ArchitecturesAllowed=x86compatible', 'ArchitecturesInstallIn64BitMode=x64compatible arm64'
}
foreach ($name in $architectures.Keys) {
    $branch = [regex]::Match($script, "(?ms)^#(?:el)?if Architecture == `"$name`"(.*?)^#(?:elif|else|endif)").Groups[1].Value
    $found = @([regex]::Matches($branch, '(?m)^Architectures\w+=[^\r\n]*') | ForEach-Object Value)
    Assert-True (($found -join '; ') -ceq ($architectures[$name] -join '; ')) "Wrong architecture directives for ${name}: $($found -join '; ')"
}
Assert-True ($script -notmatch '(?i)dotnet|\.NET Core') 'Installer script still refers to the .NET runtime'

$deleted = @([regex]::Matches($script, '(?m)^Type: files; Name: "\{app\}\\([^"]+)"') | ForEach-Object { $_.Groups[1].Value })
$difference = @(Compare-Object ($legacy | Sort-Object) ($deleted | Sort-Object))
Assert-True ($difference.Count -eq 0) "[InstallDelete] differs from the legacy file list: $($difference.InputObject -join ', ')"
Assert-True (($script -split '\[InstallDelete\]')[1].Split('[Files]')[0] -notmatch '\*|filesandordirs|dirifempty') '[InstallDelete] must not use wildcards or delete folders'
Write-Output 'PASS installer script checks'

if (-not $InstallerPath) { return }

Assert-True ($env:CI -eq 'true' -or $DisposableMachine) 'Installing requires a disposable machine: set CI=true or pass -DisposableMachine'
Assert-True ([bool] $ExePath -and [bool] $Version) '-ExePath and -Version are required with -InstallerPath'
$productKey = '{A28F1D55-3B05-4E3C-9F50-6D58C3C8A1D2}_is1'
$key64 = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$productKey"
$key32 = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\$productKey"
# Todo o Windows de CI é de 64 bits, e os três pacotes instalam em modo 64 bits nele.
$folder = Join-Path $env:ProgramW6432 'Romodoro'
$folder32 = Join-Path ${env:ProgramFiles(x86)} 'Romodoro'
$toastKey = 'HKCU:\Software\Classes\AppUserModelId\vncsmnl.Romodoro'
$dataFolder = Join-Path $env:LOCALAPPDATA 'Romodoro'
$programs = [Environment]::GetFolderPath('CommonPrograms')
$shortcuts = @(
    (Join-Path $programs 'Romodoro.lnk'),
    (Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'Romodoro.lnk')
)

# Nada é criado ou apagado se algum destino já existir: pode ser de alguém.
$existing = @(@($folder, $folder32, $key64, $key32, $toastKey, $dataFolder) + $shortcuts | Where-Object { Test-Path -LiteralPath $_ })
Assert-True ($existing.Count -eq 0) "Refusing to run, these already exist: $($existing -join '; ')"

$userFile = Join-Path $folder 'minhas-notas.txt'
$toastIcon = Join-Path $dataFolder 'toast-icon.png'
$dataFile = Join-Path $dataFolder 'preferencias-de-teste.txt'

# A partir daqui tudo o que existir nesses destinos foi criado pelo teste.
try {
    # Simula a instalação anterior: chave de desinstalação, arquivos antigos e um arquivo da pessoa.
    New-Item -ItemType Directory -Path $folder | Out-Null
    foreach ($name in $legacy) { Set-Content -LiteralPath (Join-Path $folder $name) -Value 'legacy' }
    Set-Content -LiteralPath $userFile -Value 'keep'
    New-Item -Path $key64 | Out-Null
    foreach ($value in @{
            'DisplayName' = 'Romodoro'; 'DisplayVersion' = '0.4.0'; 'Publisher' = 'vncsmnl'
            'InstallLocation' = "$folder\"; 'Inno Setup: App Path' = $folder
        }.GetEnumerator()) {
        New-ItemProperty -LiteralPath $key64 -Name $value.Key -Value $value.Value | Out-Null
    }

    $setup = Start-Process -FilePath (Resolve-Path -LiteralPath $InstallerPath).Path -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-' -Wait -PassThru
    Assert-True ($setup.ExitCode -eq 0) "Setup exit code $($setup.ExitCode)"

    $installed = Join-Path $folder 'Romodoro.exe'
    Assert-True (Test-Path -LiteralPath $installed) "Not installed in $folder"
    Assert-True (Test-Path -LiteralPath (Join-Path $folder 'LICENSE')) 'License file was not installed'
    Assert-True (-not (Test-Path -LiteralPath $folder32)) "Also installed in $folder32"
    Assert-True (-not (Test-Path -LiteralPath $key32)) 'A second uninstall entry was created in the 32-bit view'
    Assert-True ((Get-FileHash -LiteralPath $installed).Hash -eq (Get-FileHash -LiteralPath $ExePath).Hash) 'Installed executable differs from the built one'
    & (Join-Path (Join-Path (Join-Path $PSScriptRoot '..') '..') 'build\Test-Binary.ps1') -Path $installed -PeArchitecture $Architecture -MaxBytes $MaxBytes
    foreach ($name in $legacy) { Assert-True (-not (Test-Path -LiteralPath (Join-Path $folder $name))) "Legacy file was kept: $name" }
    Assert-True (Test-Path -LiteralPath $userFile) 'A file that belongs to the person was removed'

    $entry = Get-ItemProperty -LiteralPath $key64
    Assert-True ($entry.DisplayName -eq 'Romodoro') "DisplayName: $($entry.DisplayName)"
    Assert-True ($entry.DisplayVersion -eq $Version) "DisplayVersion: $($entry.DisplayVersion)"
    Assert-True ($entry.Publisher -eq 'vncsmnl') "Publisher: $($entry.Publisher)"

    $shortcut = (New-Object -ComObject Shell.Application).Namespace($programs).ParseName('Romodoro.lnk')
    Assert-True ($null -ne $shortcut) "Start menu shortcut not found in $programs"
    $aumid = $shortcut.ExtendedProperty('System.AppUserModel.ID')
    Assert-True ($aumid -eq 'vncsmnl.Romodoro') "Shortcut AppUserModelID: '$aumid'"

    # O instalador não cria estes itens; o app os grava depois, em uso.
    Assert-True (-not (Test-Path -LiteralPath $toastKey)) 'Setup created the AppUserModelId registry key'
    New-Item -Path $toastKey -Force | Out-Null
    New-Item -ItemType Directory -Force -Path $dataFolder | Out-Null
    Set-Content -LiteralPath $toastIcon -Value 'icon'
    Set-Content -LiteralPath $dataFile -Value 'keep'

    Start-Process -FilePath (Join-Path $folder 'unins000.exe') -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait
    Assert-True (-not (Test-Path -LiteralPath $installed)) 'Uninstall kept the executable'
    Assert-True (Test-Path -LiteralPath $userFile) 'Uninstall removed a file that belongs to the person'
    Assert-True (-not (Test-Path -LiteralPath $toastKey)) 'Uninstall kept the AppUserModelId registry key'
    Assert-True (-not (Test-Path -LiteralPath $toastIcon)) 'Uninstall kept the toast icon'
    Assert-True (Test-Path -LiteralPath $dataFile) 'Uninstall removed data that belongs to the person'
}
finally {
    foreach ($path in @($folder, $folder32, $key64, $key32, $toastKey, $dataFolder) + $shortcuts) {
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Recurse -Force -ErrorAction SilentlyContinue }
    }
}
Write-Output "PASS $Architecture installer: install, upgrade cleanup, shortcut and uninstall"
