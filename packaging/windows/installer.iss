; Per-user installer, no administrator rights needed.
; Build from the repository root: iscc /DVersion=0.1.0 packaging\windows\installer.iss
[Setup]
AppId={{9B7C3E52-4F0A-4E6B-9C3D-6A1E2B8D5F41}
AppName=PomoFocus
AppVersion={#Version}
DefaultDirName={autopf}\PomoFocus
DefaultGroupName=PomoFocus
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=pomofocus-{#Version}-windows-x86_64-setup
UninstallDisplayIcon={app}\pomofocus.exe

[Files]
Source: "..\..\target\release\pomofocus.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"
Source: "..\..\assets\fonts\OFL-*.txt"; DestDir: "{app}\licenses"

[Icons]
Name: "{group}\PomoFocus"; Filename: "{app}\pomofocus.exe"

[Run]
Filename: "{app}\pomofocus.exe"; Description: "Start PomoFocus"; Flags: nowait postinstall skipifsilent
