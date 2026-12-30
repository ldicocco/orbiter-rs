; The installer for Windows. tools/package.py calls Inno Setup with
; Version, Files (a folder) and Home (the address of the project).

[Setup]
AppId={{7F0B1D52-6C1E-4E0B-9C57-3B4A1D9E2F60}
AppName=orbiter-rs
AppVersion={#Version}
AppPublisher=orbiter-rs
AppPublisherURL={#Home}
; For one person. Nobody needs the password of an administrator.
PrivilegesRequired=lowest
DefaultDirName={autopf}\orbiter-rs
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile={#Files}\orbiter-rs.ico
UninstallDisplayIcon={app}\orbiter-rs.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "{#Files}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\orbiter-rs"; Filename: "{app}\orbiter-rs.exe"; IconFilename: "{app}\orbiter-rs.ico"

[Run]
Filename: "{app}\orbiter-rs.exe"; Description: "Start orbiter-rs"; Flags: nowait postinstall skipifsilent
