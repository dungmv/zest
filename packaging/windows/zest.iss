[Setup]
AppId={{7E74E14B-8A58-4D92-8319-4AA08FAA34BA}
AppName=Zest
AppVersion={#ZestVersion}
AppPublisher=dungmv
AppPublisherURL=https://github.com/dungmv/zest
DefaultDirName={localappdata}\Programs\Zest
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\..\crates\app\resources\app.ico
UninstallDisplayIcon={app}\zest.exe

[Files]
Source: "{#ZestBinary}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Zest"; Filename: "{app}\zest.exe"; WorkingDir: "{app}"
