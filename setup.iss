[Setup]
AppName=MyDeck
AppVersion=1.0
DefaultDirName={localappdata}\MyDeck
DisableDirPage=yes
PrivilegesRequired=lowest
OutputDir=release
OutputBaseFilename=MyDeck-Setup
SetupIconFile=mydeck-window\logo.ico
UninstallDisplayIcon={app}\mydeck-window.exe

[Files]
Source: "pc\target\release\mydeck.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "mydeck-window\target\release\mydeck-window.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userdesktop}\MyDeck"; Filename: "{app}\mydeck-window.exe"
Name: "{userprograms}\MyDeck"; Filename: "{app}\mydeck-window.exe"
Name: "{userstartup}\MyDeck"; Filename: "{app}\mydeck.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\mydeck.exe"; WorkingDir: "{app}"; Flags: nowait
Filename: "notepad.exe"; Parameters: """{app}\pin.txt"""; Description: "Show my PIN"; Flags: postinstall nowait

[UninstallRun]
Filename: "taskkill.exe"; Parameters: "/F /IM mydeck.exe /IM mydeck-window.exe"; Flags: runhidden; RunOnceId: "stop"

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var Code: Integer;
begin
  Exec('taskkill.exe', '/F /IM mydeck.exe /IM mydeck-window.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Result := '';
end;
