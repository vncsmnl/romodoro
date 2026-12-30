#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Architecture
  #define Architecture "x64"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\romodoro.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

[Setup]
; Não mudar o AppId: é ele que faz a atualização sobre as versões anteriores.
AppId={{A28F1D55-3B05-4E3C-9F50-6D58C3C8A1D2}
AppName=Romodoro
AppVersion={#AppVersion}
AppPublisher=vncsmnl
AppPublisherURL=https://github.com/vncsmnl/romodoro
DefaultDirName={autopf}\Romodoro
DisableProgramGroupPage=yes
PrivilegesRequired=admin
MinVersion=10.0.17763
; HKCU e {localappdata} abaixo são intencionais (limpeza da identidade do toast).
UsedUserAreasWarning=no
#if Architecture == "x64"
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#elif Architecture == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#elif Architecture == "x86"
ArchitecturesAllowed=x86compatible
; Até a 0.4.0 o pacote x86 instalava em modo 64 bits no Windows de 64 bits. Mantido para
; atualizar sobre a mesma pasta e chave; em 32 bits ficariam duas instalações.
ArchitecturesInstallIn64BitMode=x64compatible arm64
#else
  #error Arquitetura desconhecida
#endif
SetupIconFile=..\assets\images\romodoro.ico
UninstallDisplayIcon={app}\Romodoro.exe
OutputDir={#OutputDir}
OutputBaseFilename=Romodoro-win-{#Architecture}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName=Romodoro
VersionInfoCompany=vncsmnl
VersionInfoDescription=Romodoro
VersionInfoProductName=Romodoro
VersionInfoVersion={#AppVersion}.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "portuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; Arquivos das versões 0.3.0 e 0.4.0 (.NET + Avalonia). Lista exata, sem curingas,
; para nunca apagar um arquivo que a pessoa tenha posto na pasta.
Type: files; Name: "{app}\Avalonia.Base.dll"
Type: files; Name: "{app}\Avalonia.Controls.dll"
Type: files; Name: "{app}\Avalonia.DesignerSupport.dll"
Type: files; Name: "{app}\Avalonia.Desktop.dll"
Type: files; Name: "{app}\Avalonia.Dialogs.dll"
Type: files; Name: "{app}\Avalonia.Fonts.Inter.dll"
Type: files; Name: "{app}\Avalonia.FreeDesktop.AtSpi.dll"
Type: files; Name: "{app}\Avalonia.FreeDesktop.dll"
Type: files; Name: "{app}\Avalonia.HarfBuzz.dll"
Type: files; Name: "{app}\Avalonia.Markup.Xaml.dll"
Type: files; Name: "{app}\Avalonia.Markup.dll"
Type: files; Name: "{app}\Avalonia.Metal.dll"
Type: files; Name: "{app}\Avalonia.MicroCom.dll"
Type: files; Name: "{app}\Avalonia.Native.dll"
Type: files; Name: "{app}\Avalonia.OpenGL.dll"
Type: files; Name: "{app}\Avalonia.Remote.Protocol.dll"
Type: files; Name: "{app}\Avalonia.Skia.dll"
Type: files; Name: "{app}\Avalonia.Themes.Fluent.dll"
Type: files; Name: "{app}\Avalonia.Vulkan.dll"
Type: files; Name: "{app}\Avalonia.Win32.Automation.dll"
Type: files; Name: "{app}\Avalonia.Win32.dll"
Type: files; Name: "{app}\Avalonia.X11.dll"
Type: files; Name: "{app}\Avalonia.dll"
Type: files; Name: "{app}\HarfBuzzSharp.dll"
Type: files; Name: "{app}\MicroCom.Runtime.dll"
Type: files; Name: "{app}\Romodoro.deps.json"
Type: files; Name: "{app}\Romodoro.dll"
Type: files; Name: "{app}\Romodoro.runtimeconfig.json"
Type: files; Name: "{app}\SkiaSharp.dll"
Type: files; Name: "{app}\Tmds.DBus.Protocol.dll"
Type: files; Name: "{app}\av_libglesv2.dll"
Type: files; Name: "{app}\libHarfBuzzSharp.dll"
Type: files; Name: "{app}\libHarfBuzzSharp.pdb"
Type: files; Name: "{app}\libSkiaSharp.dll"
Type: files; Name: "{app}\libSkiaSharp.pdb"

[Registry]
; O app registra estes dois itens para mostrar notificações; o instalador não os cria,
; só os remove na desinstalação. As preferências ficam. Como o desinstalador roda como
; administrador, numa conta comum que elevou com outra senha o HKCU e o LOCALAPPDATA
; são os da conta administradora, e os itens da pessoa permanecem.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\vncsmnl.Romodoro"; Flags: dontcreatekey uninsdeletekey

[UninstallDelete]
Type: files; Name: "{localappdata}\Romodoro\toast-icon.png"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "Romodoro.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Romodoro"; Filename: "{app}\Romodoro.exe"; AppUserModelID: "vncsmnl.Romodoro"
Name: "{autodesktop}\Romodoro"; Filename: "{app}\Romodoro.exe"; AppUserModelID: "vncsmnl.Romodoro"; Tasks: desktopicon

[Run]
Filename: "{app}\Romodoro.exe"; Description: "{cm:LaunchProgram,Romodoro}"; Flags: nowait postinstall skipifsilent
