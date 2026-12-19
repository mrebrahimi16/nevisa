[Setup]
; Keep the upgrade identity of existing installations.
AppId=DeskDict
AppName=Nevisa
AppVersion=0.1.0
DefaultDirName={localappdata}\Programs\Nevisa
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Nevisa-Setup-x64
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\Nevisa.exe
WizardStyle=modern

[Files]
Source: "..\dist\Nevisa\Nevisa.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\Nevisa\models\en-fa.tzf"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\Nevisa\models\silero_vad.onnx"; DestDir: "{app}\models"; Flags: ignoreversion
Source: "..\dist\Nevisa\LICENSE"; DestDir: "{app}"
Source: "..\dist\Nevisa\README.md"; DestDir: "{app}"
Source: "..\dist\Nevisa\README.fa.md"; DestDir: "{app}"
Source: "..\dist\Nevisa\assets\windows-panel.png"; DestDir: "{app}\assets"

[Icons]
Name: "{userprograms}\Nevisa\Nevisa"; Filename: "{app}\Nevisa.exe"
Name: "{userprograms}\Nevisa\Nevisa CLI"; Filename: "{cmd}"; Parameters: "/K Nevisa.exe --help"; WorkingDir: "{app}"
