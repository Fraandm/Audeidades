#define AppName "Audeidades"
#define AppVersion "0.1.0"

[Setup]
AppId={{BC7B53D0-6C46-4AB7-8911-33B73ED68C6F}
AppName={#AppName}
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\Audeidades
DefaultGroupName=Audeidades
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Audeidades-Setup-0.1.0
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\audeidades.exe

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "..\target\release\audeidades.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\runtime\piper\*"; DestDir: "{app}\runtime\piper"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\voices\es_MX-claude-high.onnx*"; DestDir: "{app}\voices"; Flags: ignoreversion
Source: "..\voices\es_MX-laura-high.onnx*"; DestDir: "{app}\voices"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "TERCEROS.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Audeidades"; Filename: "{app}\audeidades.exe"
Name: "{autodesktop}\Audeidades"; Filename: "{app}\audeidades.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; Flags: unchecked

[Run]
Filename: "{app}\audeidades.exe"; Description: "Abrir Audeidades"; Flags: nowait postinstall skipifsilent
