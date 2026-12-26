; Developer-only temporary TSF registration test. Leaves no permanent install.
#define B64 "..\target\x86_64-pc-windows-gnullvm\release\"
#define B32 "..\target\i686-pc-windows-gnullvm\release\"
[Setup]
AppName=7arf TSF registration test
AppVersion=0.2.0
CreateAppDir=no
Uninstallable=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\target
OutputBaseFilename=7arf-TSF-Trial
SetupLogging=yes
DisableWelcomePage=yes
DisableReadyPage=yes
DisableFinishedPage=yes
CloseApplications=no
RestartApplications=no
[Files]
Source: "{#B64}profile-trial.exe"; Flags: dontcopy
Source: "{#B64}registered-probe.exe"; DestName: "probe64.exe"; Flags: dontcopy
Source: "{#B32}registered-probe.exe"; DestName: "probe32.exe"; Flags: dontcopy
Source: "{#B64}sevenarf.dll"; DestName: "sevenarf64-020.dll"; Flags: dontcopy
Source: "{#B32}sevenarf.dll"; DestName: "sevenarf32-020.dll"; Flags: dontcopy
[Code]
const
  Base = 'C:\Program Files\7arf-TSF-Trial';
  Id = '{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}';
  Key = 'Software\Classes\CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}';
var
  Status: Integer;
procedure Stage(Name: String);
begin
  ExtractTemporaryFile(Name);
  if not FileCopy(ExpandConstant('{tmp}\')+Name, Base+'\'+Name, True) then
    RaiseException('Cannot stage '+Name);
end;
procedure Bind(View: Integer; Name: String);
begin
  if not RegWriteStringValue(View, Key+'\InprocServer32', '', Base+'\'+Name) or
     not RegWriteStringValue(View, Key+'\InprocServer32', 'ThreadingModel', 'Apartment') then
    RaiseException('Cannot register '+Name);
end;
function Check(Name, Args: String; StandardUser: Boolean): Boolean;
var
  Code: Integer;
begin
  Code := -1;
  if StandardUser then
    Result := ExecAsOriginalUser(Base+'\'+Name,Args,Base,SW_HIDE,ewWaitUntilTerminated,Code)
  else
    Result := Exec(Base+'\'+Name,Args,Base,SW_HIDE,ewWaitUntilTerminated,Code);
  Log(Format('7arf test %s %s exit=%.8x',[Name,Args,Code]));
  Result := Result and (Code=0);
end;
procedure CleanupFile(Name: String);
begin
  if FileExists(Base+'\'+Name) and not DeleteFile(Base+'\'+Name) then
    Status := 9;
end;
procedure CurStepChanged(Step: TSetupStep);
var
  RegOK, Test64, Test32: Boolean;
begin
  if Step<>ssInstall then Exit;
  Status := 1;
  if (ExpandConstant('{pf64}')<>'C:\Program Files') or DirExists(Base) or
     RegKeyExists(HKLM64,Key) or RegKeyExists(HKLM32,Key) or
     RegKeyExists(HKLM64,'Software\Microsoft\CTF\TIP\'+Id) or
     RegKeyExists(HKCU,'Software\Microsoft\CTF\TIP\'+Id) then Exit;
  if not CreateDir(Base) then Exit;
  RegOK := False;
  try
    Stage('profile-trial.exe');
    Stage('sevenarf64-020.dll');
    Stage('sevenarf32-020.dll');
    Stage('probe64.exe');
    Stage('probe32.exe');
    Bind(HKLM64,'sevenarf64-020.dll');
    Bind(HKLM32,'sevenarf32-020.dll');
    Status := 2;
    RegOK := Check('profile-trial.exe','register',False);
    if RegOK then begin
      Test64 := Check('probe64.exe','',True);
      Test32 := Check('probe32.exe','',True);
      Status := 0;
      if not Test64 then Status := Status+3;
      if not Test32 then Status := Status+4;
    end;
  finally
    if RegOK and not Check('profile-trial.exe','unregister',False) then Status := 8;
    if RegKeyExists(HKLM64,Key) and not RegDeleteKeyIncludingSubkeys(HKLM64,Key) then Status := 8;
    if RegKeyExists(HKLM32,Key) and not RegDeleteKeyIncludingSubkeys(HKLM32,Key) then Status := 8;
    if RegKeyExists(HKLM64,'Software\Microsoft\CTF\TIP\'+Id) then Status := 8;
    CleanupFile('profile-trial.exe');
    CleanupFile('sevenarf64-020.dll');
    CleanupFile('sevenarf32-020.dll');
    CleanupFile('probe64.exe');
    CleanupFile('probe32.exe');
    if not RemoveDir(Base) then Status := 9;
    Log(Format('7arf test status=%d',[Status]));
  end;
end;
function GetCustomSetupExitCode: Integer;
begin
  Result := Status;
end;
