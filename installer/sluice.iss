; Installer of Sluice for Inno Setup. It installs for the current user only, so it
; needs no administrator rights. The release workflow builds it with
;   ISCC /DAppVersion=x.y.z installer\sluice.iss
; after `cargo build --release -p sluice-app`.

#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=x.y.z installer\sluice.iss
#endif

[Setup]
; Never change the AppId, an update finds the installed program by it.
AppId={{6B0F3C1E-8D4A-4E57-9C2B-5A7E1D9F4B36}
AppName=Sluice
AppVersion={#AppVersion}
AppPublisher=kiranfin
DefaultDirName={autopf}\Sluice
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\artifacts\release
OutputBaseFilename=Sluice-{#AppVersion}-setup
SetupIconFile=..\crates\sluice-app\assets\app-icon\sluice.ico
UninstallDisplayIcon={app}\Sluice.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\sluice-app.exe"; DestDir: "{app}"; DestName: "Sluice.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Sluice"; Filename: "{app}\Sluice.exe"
Name: "{autodesktop}\Sluice"; Filename: "{app}\Sluice.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Sluice.exe"; Description: "{cm:LaunchProgram,Sluice}"; Flags: nowait postinstall skipifsilent
