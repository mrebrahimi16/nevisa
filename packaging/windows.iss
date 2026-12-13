[Setup]
AppId=DeskDict
AppName=DeskDict
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\DeskDict
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=DeskDict-Setup-x64
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\DeskDict.exe
WizardStyle=modern

[Files]
Source: "..\dist\DeskDict-Rust\DeskDict.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\DeskDict-Rust\models\en-fa.tzf"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\DeskDict-Rust\models\silero_vad.onnx"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\DeskDict-Rust\LICENSE"; DestDir: "{app}"
Source: "..\dist\DeskDict-Rust\README.md"; DestDir: "{app}"
Source: "..\dist\DeskDict-Rust\README.fa.md"; DestDir: "{app}"
Source: "..\dist\DeskDict-Rust\assets\windows-panel.png"; DestDir: "{app}\assets"

[Icons]
Name: "{userprograms}\DeskDict\DeskDict"; Filename: "{app}\DeskDict.exe"
Name: "{userprograms}\DeskDict\DeskDict CLI"; Filename: "{cmd}"; Parameters: "/K DeskDict.exe --help"; WorkingDir: "{app}"
