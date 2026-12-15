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
ChangesEnvironment=yes

[Tasks]
Name: "addtopath"; Description: "Add Zest to PATH"; GroupDescription: "Command line (open a new terminal after setup):"

[Files]
Source: "{#ZestBinary}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Zest"; Filename: "{app}\zest.exe"; WorkingDir: "{app}"

[Code]
const
  OwnerKey = 'Software\Zest\Installer';

function ReadPath(var Value: String): Boolean;
begin
  Value := '';
  Result := not RegValueExists(HKCU, 'Environment', 'Path') or
    RegQueryStringValue(HKCU, 'Environment', 'Path', Value);
end;

function SameFolder(Entry, Folder: String): Boolean;
begin
  Result := CompareText(RemoveBackslashUnlessRoot(RemoveQuotes(Trim(Entry))),
    RemoveBackslashUnlessRoot(Folder)) = 0;
end;

{ Return the last match, since setup appends its entry. Keep unrelated
  entries, including empty ones and references such as %USERPROFILE%, intact. }
function FindFolder(Value, Folder: String; var Start, Count: Integer): Boolean;
var
  I, First: Integer;
begin
  Result := False;
  First := 1;
  Value := Value + ';';
  for I := 1 to Length(Value) do
    if Value[I] = ';' then begin
      if SameFolder(Copy(Value, First, I - First), Folder) then begin
        Start := First;
        Count := I - First;
        Result := True;
      end;
      First := I + 1;
    end;
end;

function RemoveOwnedPath: Boolean;
var
  Folder, Value: String;
  Start, Count: Integer;
begin
  Result := True;
  if not RegQueryStringValue(HKCU, OwnerKey, 'PathEntry', Folder) then exit;
  if Folder = '' then exit;
  Result := ReadPath(Value);
  if not Result then exit;
  if FindFolder(Value, Folder, Start, Count) then begin
    if Start > 1 then begin
      Start := Start - 1;
      Count := Count + 1;
    end else if Count < Length(Value) then
      Count := Count + 1;
    Delete(Value, Start, Count);
    Result := RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Value);
  end;
  if Result then begin
    RegDeleteValue(HKCU, OwnerKey, 'PathEntry');
    RegDeleteKeyIfEmpty(HKCU, OwnerKey);
  end;
end;

function UpdatePath: Boolean;
var
  Folder, Value, Owned: String;
  Start, Count: Integer;
begin
  Folder := ExpandConstant('{app}');
  if not WizardIsTaskSelected('addtopath') then begin
    Result := RemoveOwnedPath;
    exit;
  end;
  Result := False;
  if Pos(';', Folder) > 0 then exit;
  if RegQueryStringValue(HKCU, OwnerKey, 'PathEntry', Owned) then
    if not SameFolder(Owned, Folder) then
      if not RemoveOwnedPath then exit;
  if not ReadPath(Value) then exit;
  Result := True;
  if FindFolder(Value, Folder, Start, Count) then exit;
  if Value <> '' then Value := Value + ';';
  Result := RegWriteStringValue(HKCU, OwnerKey, 'PathEntry', Folder);
  if not Result then exit;
  Result := RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Value + Folder);
  if not Result then RegDeleteValue(HKCU, OwnerKey, 'PathEntry');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    if not UpdatePath then
      SuppressibleMsgBox('Zest was installed, but setup could not update your user PATH.',
        mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    if not RemoveOwnedPath then
      Log('Could not remove Zest from the user PATH.');
end;
