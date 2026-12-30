#define Name "hanji"

[Setup]
AppId={{A58F29AC-B4EF-4868-A349-0793759658B8}
AppName={#Name}
AppVersion={#Version}
VersionInfoVersion={#Version}
UninstallDisplayName={#Name}
OutputBaseFilename={#Name}-setup-{#Version}
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#Name}
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0.22000
CloseApplications=no
AllowCancelDuringInstall=no
WizardStyle=modern dynamic
SolidCompression=yes

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"

[Messages]
WindowsVersionNotSupported=hanji를 설치하지 못했어요. x64 기반 프로세서를 쓰는 Windows 11에서 설치해 주세요
ConfirmUninstall=hanji를 제거할까요? 열린 탭의 프로그램이 모두 끝나요. 탭 기록과 설정은 남아요

[CustomMessages]
FileNotMoved=hanji를 설치하지 못했어요. 쓰던 버전은 그대로예요. 잠시 뒤에 다시 시도해 주세요

[Dirs]
Name: "{app}"; Flags: uninsalwaysuninstall

[Files]
Source: "{#Files}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#Name}"; Filename: "{app}\hanji.exe"

[Registry]
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\kr.co.salesmaker.hanji"; Flags: dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "{#Name}"; Flags: dontcreatekey uninsdeletevalue

[Code]
const
  LongestCountOfAttempts = 50;
  PauseBetweenTwoAttempts = 200;

function NamesOfTheFiles: TArrayOfString;
begin
  Result := StringSplit('{#NamesOfTheFiles}', ['|'], stExcludeEmpty);
end;

function FolderOfTheReplaced: String;
begin
  Result := ExpandConstant('{app}\replaced');
end;

function NewFolderInsideTheReplaced: String;
var
  Number: Integer;
begin
  Number := 0;
  repeat
    Number := Number + 1;
    Result := FolderOfTheReplaced + '\' + IntToStr(Number);
  until not DirExists(Result);
end;

function MoveTheFiles(const Source, Target: String): Boolean;
var
  Names: TArrayOfString;
  I: Integer;
begin
  Result := True;
  Names := NamesOfTheFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    if Result and FileExists(Source + '\' + Names[I]) then
      Result := RenameFile(Source + '\' + Names[I], Target + '\' + Names[I]);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Installed, Replaced: String;
begin
  Installed := ExpandConstant('{app}');
  Replaced := NewFolderInsideTheReplaced;
  if DirExists(Installed) and not (ForceDirectories(Replaced) and MoveTheFiles(Installed, Replaced)) then
  begin
    MoveTheFiles(Replaced, Installed);
    RemoveDir(Replaced);
    RemoveDir(FolderOfTheReplaced);
    Result := CustomMessage('FileNotMoved');
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    DelTree(FolderOfTheReplaced, True, True, True);
end;

function IsStartedWith(const Wanted: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Wanted) = 0 then
      Result := True;
end;

function InitializeUninstall: Boolean;
begin
  Result := True;
  if UninstallSilent and not IsStartedWith('/VERYSILENT') then
    Result := MsgBox(SetupMessage(msgConfirmUninstall), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
end;

function IsOfTheInstalledFolder(const Path: String): Boolean;
begin
  Result :=
    (Pos(Lowercase(ExpandConstant('{app}\')), Lowercase(Path)) = 1) and
    (CompareText(Path, ExpandConstant('{uninstallexe}')) <> 0);
end;

procedure EndTheInstalledPrograms;
var
  Locator, Service, Processes, Process: Variant;
  I: Integer;
begin
  Locator := CreateOleObject('WbemScripting.SWbemLocator');
  Service := Locator.ConnectServer('.', 'root\cimv2');
  Processes := Service.ExecQuery('SELECT * FROM Win32_Process');
  for I := 0 to Processes.Count - 1 do
    try
      Process := Processes.ItemIndex(I);
      if not VarIsNull(Process.ExecutablePath) then
        if IsOfTheInstalledFolder(Process.ExecutablePath) then
          Process.Terminate();
    except
      Log(GetExceptionMessage);
    end;
end;

function TakeTheFilesAway: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
begin
  Result := not DirExists(FolderOfTheReplaced) or DelTree(FolderOfTheReplaced, True, True, True);
  Names := NamesOfTheFiles;
  for I := 0 to GetArrayLength(Names) - 1 do
    if FileExists(ExpandConstant('{app}\') + Names[I]) then
      if not DeleteFile(ExpandConstant('{app}\') + Names[I]) then
        Result := False;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Attempt: Integer;
begin
  if CurUninstallStep = usUninstall then
    for Attempt := 1 to LongestCountOfAttempts do
    begin
      EndTheInstalledPrograms;
      if TakeTheFilesAway then
        Exit;
      Sleep(PauseBetweenTwoAttempts);
    end;
end;
