#ifndef SourceDir
  #error "Provide SourceDir to ISCC"
#endif
#ifndef OutputDir
  #error "Provide OutputDir to ISCC"
#endif
[Setup]
AppId={{C0F37737-66A2-48D7-8F48-8EF2AD50E11C}
AppName=ZenCord Desktop
AppVersion=0.2.0-experimental.1
AppPublisher=ZenCord contributors
AppPublisherURL=https://github.com/zenmeowt/ZenCord
DefaultDirName={localappdata}\Programs\ZenCord
DefaultGroupName=ZenCord
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\ZenCord.exe
OutputDir={#OutputDir}
OutputBaseFilename=ZenCord-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE
[Files]
Source: "{#SourceDir}\ZenCord.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\*.txt"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\ZenCord Desktop"; Filename: "{app}\ZenCord.exe"
Name: "{group}\Uninstall ZenCord Desktop"; Filename: "{uninstallexe}"
Name: "{autodesktop}\ZenCord Desktop"; Filename: "{app}\ZenCord.exe"; Tasks: desktopicon
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
[Run]
Filename: "{app}\ZenCord.exe"; Description: "Launch ZenCord Desktop"; Flags: nowait postinstall skipifsilent
