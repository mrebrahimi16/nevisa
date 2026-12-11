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
Source: "..\dist\DeskDict\DeskDict.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\DeskDict\dictate.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\DeskDict\deskdict-engine.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\DeskDict\models\en-fa.tzf"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\DeskDict\models\silero_vad.onnx"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\DeskDict\LICENSE"; DestDir: "{app}"
Source: "..\dist\DeskDict\README.md"; DestDir: "{app}"
Source: "..\dist\DeskDict\README.fa.md"; DestDir: "{app}"

[Icons]
Name: "{userprograms}\DeskDict\DeskDict"; Filename: "{app}\DeskDict.exe"
Name: "{userprograms}\DeskDict\DeskDict CLI"; Filename: "{cmd}"; Parameters: "/K dictate.exe --help"; WorkingDir: "{app}"
