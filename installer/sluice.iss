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
; As Windows speaks, without asking. The first language is the one for all others.
ShowLanguageDialog=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\sluice-app.exe"; DestDir: "{app}"; DestName: "Sluice.exe"; Flags: ignoreversion

[Icons]
; The same AppUserModelID as in app.rs, otherwise the taskbar shows a pinned Sluice twice.
Name: "{autoprograms}\Sluice"; Filename: "{app}\Sluice.exe"; AppUserModelID: "kiranfin.Sluice"
Name: "{autodesktop}\Sluice"; Filename: "{app}\Sluice.exe"; AppUserModelID: "kiranfin.Sluice"; Tasks: desktopicon

[Registry]
; Sluice itself writes this key for its messages. Setup only takes it away again.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\kiranfin.Sluice"; Flags: dontcreatekey uninsdeletekey

[Run]
Filename: "{app}\Sluice.exe"; Description: "{cm:LaunchProgram,Sluice}"; Flags: nowait postinstall skipifsilent
; After an update that Sluice itself started, it opens again.
Filename: "{app}\Sluice.exe"; Flags: nowait; Check: StartedBySluice

[Code]
// Sluice calls Setup with /SILENT and /SLUICEUPDATE=1, nobody else does.
function StartedBySluice: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:SLUICEUPDATE|0}') = '1');
end;
