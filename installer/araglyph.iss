#define Version "0.4.3"
#define Dll64 "araglyph64-043.dll"
#define Dll32 "araglyph32-043.dll"
#define B64 "..\target\x86_64-pc-windows-gnullvm\release\"
#define B32 "..\target\i686-pc-windows-gnullvm\release\"
#define Key "Software\Classes\CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"
[Setup]
AppId={{40964438-57B6-4312-BBA0-8CA84C9C4F25}
AppName=Araglyph
AppVersion={#Version}
AppPublisher=I.Y. (Nin9sKi)
AppPublisherURL=https://github.com/Nin9sKi/Araglyph
AppSupportURL=https://github.com/Nin9sKi/Araglyph/issues
AppVerName=Araglyph {#Version}
VersionInfoVersion={#Version}.0
VersionInfoCompany=I.Y. (Nin9sKi)
VersionInfoProductName=Araglyph
VersionInfoDescription=Araglyph Setup — Native Franco Arabic transliteration for Windows
VersionInfoCopyright=Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved.
VersionInfoOriginalFileName=Araglyph-Setup.exe
LicenseFile=..\LICENSE
DefaultDirName={autopf}\Araglyph
DefaultGroupName=Araglyph
DisableDirPage=yes
DisableProgramGroupPage=yes
UsePreviousAppDir=no
UsePreviousGroup=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
#ifdef RollbackTest
OutputDir=..\target
OutputBaseFilename=Araglyph-rollback-test
#else
OutputDir=..\dist
OutputBaseFilename=Araglyph-Setup
#endif
SetupIconFile=..\assets\araglyph.ico
UninstallDisplayIcon={app}\Araglyph.exe
UninstallDisplayName=Araglyph
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
RestartIfNeededByRun=no
SetupLogging=yes
UninstallLogging=yes
#ifdef Sign
SignTool=araglyph
SignedUninstaller=yes
#endif
[Tasks]
Name: "desktop"; Description: "Create a desktop shortcut"; Flags: unchecked
[Files]
Source: "{#B64}araglyph-helper.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#B64}Araglyph.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#B64}araglyph.dll"; DestDir: "{app}"; DestName: "{#Dll64}"; Flags: ignoreversion; BeforeInstall: ClearIfLocked('{#Dll64}')
Source: "{#B32}araglyph.dll"; DestDir: "{app}"; DestName: "{#Dll32}"; Flags: ignoreversion; BeforeInstall: ClearIfLocked('{#Dll32}')
Source: "{#B64}araglyph-probe.exe"; DestDir: "{app}"; DestName: "probe64.exe"; Flags: ignoreversion
Source: "{#B32}araglyph-probe.exe"; DestDir: "{app}"; DestName: "probe32.exe"; Flags: ignoreversion
Source: "..\data\lexicon.tsv"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\data\bigrams.tsv"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\USER_GUIDE.md"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\Araglyph"; Filename: "{app}\Araglyph.exe"
Name: "{autodesktop}\Araglyph"; Filename: "{app}\Araglyph.exe"; Tasks: desktop
[Registry]
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"; Flags: uninsdeletekeyifempty
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"; Flags: uninsdeletekeyifempty
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\{#Dll64}"; Flags: uninsdeletekey
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\{#Dll32}"; Flags: uninsdeletekey
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Araglyph"; Flags: dontcreatekey uninsdeletevalue
[Code]
const
  ClassKey = '{#Key}';
  TipKey = 'Software\Microsoft\CTF\TIP\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}';
  MOVEFILE_DELAY_UNTIL_REBOOT = $4;
  ProfileLookupFailed = -2147178730; { 0x8004A716, GetProfile returned E_FAIL }
var
  Existing, WasLegacy7arf, Created, Staged, Listed, AppDirExisted: Boolean;
  StagedCount: Integer;
  Names: array[0..7] of String;
  BackedUp: array[0..7] of Boolean;
  MovedAside: array[0..7] of String;
  PrevDll64, PrevDll32: String;
  LockedNotice: String;

function MoveFileExW(lpExistingFileName: String; lpNewFileName: LongInt; dwFlags: DWORD): BOOL;
  external 'MoveFileExW@kernel32.dll stdcall';

function GetTickCount: DWORD;
  external 'GetTickCount@kernel32.dll stdcall';

function RunTool(Path, Params: String; UserMode: Boolean): Integer;
var
  Started: Boolean;
  Code: Integer;
  Report, Args: String;
  Detail: AnsiString;
begin
  Args := Params;
  if UserMode then
    Report := AddBackslash(GetEnv('TEMP')) + 'araglyph-' + ExtractFileName(ExpandConstant('{tmp}')) + '-' + IntToStr(GetTickCount) + '.log'
  else begin
    Report := ExpandConstant('{tmp}\araglyph-helper.log');
    DeleteFile(Report);
  end;
  if Params <> '--exit' then
    Args := Trim(Params + ' --log "' + Report + '"');
  Log(Format('Araglyph launching %s %s originalUser=%d',[Path,Params,Ord(UserMode)]));
  if UserMode then
    Started := ExecAsOriginalUser(Path,Args,ExtractFileDir(Path),SW_HIDE,ewWaitUntilTerminated,Code)
  else
    Started := Exec(Path,Args,ExtractFileDir(Path),SW_HIDE,ewWaitUntilTerminated,Code);
  if LoadStringFromFile(Report, Detail) then begin
    Log('Araglyph helper: ' + Trim(String(Detail)));
    if not UserMode then DeleteFile(Report);
  end;
  Log(Format('Araglyph %s %s started=%d code=%.8x',[ExtractFileName(Path),Params,Ord(Started),Code]));
  if not Started and (Code=0) then Code := -1;
  Result := Code;
end;

function Helper(Verb: String): Integer;
begin
  Result := RunTool(ExpandConstant('{app}\araglyph-helper.exe'),Verb,False);
end;

function MatchesDllPrefix(Path, Prefix: String): Boolean;
begin
  Result := (Length(Path) >= Length(Prefix) + 4) and
            (CompareText(Copy(Path, 1, Length(Prefix)), Prefix) = 0) and
            (CompareText(Copy(Path, Length(Path) - 3, 4), '.dll') = 0);
end;

function OwnedAny(View: Integer; Bits: String; var CurrentPath: String; var IsLegacy: Boolean): Boolean;
var
  Path, AraglyphPrefix, LegacyPrefix: String;
begin
  Result := False;
  CurrentPath := '';
  IsLegacy := False;
  if not RegQueryStringValue(View,ClassKey+'\InprocServer32','',Path) then Exit;
  AraglyphPrefix := ExpandConstant('{app}\araglyph')+Bits;
  LegacyPrefix := ExpandConstant('{autopf}\7arf\sevenarf')+Bits;
  if MatchesDllPrefix(Path, AraglyphPrefix) then begin
    CurrentPath := Path;
    Result := True;
  end else if MatchesDllPrefix(Path, LegacyPrefix) then begin
    CurrentPath := Path;
    IsLegacy := True;
    Result := True;
  end;
end;

function InUse(FileName: String): Boolean;
var
  F: TFileStream;
begin
  Result := False;
  if not FileExists(FileName) then Exit;
  try
    F := TFileStream.Create(FileName,fmOpenReadWrite or fmShareExclusive);
    F.Free;
  except
    Result := True;
  end;
end;

function MoveLockedToWinTemp(FullPath: String): Boolean;
var
  DestDir, DestPath: String;
begin
  Result := False;
  if not FileExists(FullPath) then Exit;
  DestDir := ExpandConstant('{win}\Temp');
  DestPath := Format('%s\araglyph-old-%u-%s', [DestDir, GetTickCount, ExtractFileName(FullPath)]);
  if RenameFile(FullPath, DestPath) then begin
    MoveFileExW(DestPath, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
    Result := True;
  end else begin
    DestPath := Format('%s.prev.%u', [FullPath, GetTickCount]);
    if RenameFile(FullPath, DestPath) then begin
      MoveFileExW(DestPath, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
      Result := True;
    end;
  end;
end;

procedure ClearIfLocked(FileName: String);
var
  Dest: String;
begin
  Dest := ExpandConstant('{app}\') + FileName;
  if FileExists(Dest) and InUse(Dest) then
    MoveLockedToWinTemp(Dest);
end;

function DescribeLocks(FullPath: String): String;
var
  Tool, OutFile, CmdArgs: String;
  Code: Integer;
  Content: AnsiString;
begin
  Result := '';
  Tool := ExpandConstant('{app}\araglyph-helper.exe');
  if not FileExists(Tool) then Exit;
  OutFile := ExpandConstant('{tmp}\araglyph-locks.txt');
  DeleteFile(OutFile);
  CmdArgs := Format('check-locks --out "%s" "%s"', [OutFile, FullPath]);
  if Exec(Tool, CmdArgs, ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) then begin
    if FileExists(OutFile) and LoadStringFromFile(OutFile, Content) then begin
      Result := Trim(String(Content));
      StringChangeEx(Result, #13#10, ', ', True);
    end;
    DeleteFile(OutFile);
  end;
end;

procedure CleanupOldDllsIn(Dir, Pattern, Keep64, Keep32: String; RecordLocks: Boolean);
var
  FindRec: TFindRec;
  Full, Base, Holders: String;
begin
  if not DirExists(Dir) then Exit;
  if FindFirst(AddBackslash(Dir) + Pattern, FindRec) then begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then begin
          Base := FindRec.Name;
          if (CompareText(Base, Keep64) <> 0) and (CompareText(Base, Keep32) <> 0) then begin
            Full := AddBackslash(Dir) + Base;
            if not DeleteFile(Full) then begin
              if RecordLocks then begin
                Holders := DescribeLocks(Full);
                if LockedNotice <> '' then LockedNotice := LockedNotice + #13#10;
                if Holders <> '' then
                  LockedNotice := LockedNotice + '• ' + Base + ' (held by: ' + Holders + ')'
                else
                  LockedNotice := LockedNotice + '• ' + Base;
              end;
              if not MoveLockedToWinTemp(Full) then
                MoveFileExW(Full, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
            end;
          end;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

procedure CleanupLegacy7arf;
var
  LegacyDir, LegacyGroup, LegacyDesktop, LegacyUserDesktop: String;
  I: Integer;
  LegacyFiles: array[0..10] of String;
begin
  LegacyDir := ExpandConstant('{autopf}\7arf');
  if DirExists(LegacyDir) then begin
    CleanupOldDllsIn(LegacyDir, 'sevenarf*.dll*', '', '', False);
    LegacyFiles[0] := '7arf.exe';
    LegacyFiles[1] := 'profile-trial.exe';
    LegacyFiles[2] := 'probe64.exe';
    LegacyFiles[3] := 'probe32.exe';
    LegacyFiles[4] := 'LICENSE';
    LegacyFiles[5] := 'THIRD_PARTY_LICENSES.md';
    LegacyFiles[6] := 'THIRD_PARTY_NOTICES.txt';
    LegacyFiles[7] := 'USER_GUIDE.md';
    LegacyFiles[8] := 'engine.sha256';
    LegacyFiles[9] := 'unins000.exe';
    LegacyFiles[10] := 'unins000.dat';
    for I := 0 to 10 do begin
      if FileExists(LegacyDir + '\' + LegacyFiles[I]) then begin
        if not DeleteFile(LegacyDir + '\' + LegacyFiles[I]) then
          MoveLockedToWinTemp(LegacyDir + '\' + LegacyFiles[I]);
      end;
    end;
    if FileExists(LegacyDir + '\data\lexicon.tsv') then DeleteFile(LegacyDir + '\data\lexicon.tsv');
    if FileExists(LegacyDir + '\data\bigrams.tsv') then DeleteFile(LegacyDir + '\data\bigrams.tsv');
    RemoveDir(LegacyDir + '\data');
    RemoveDir(LegacyDir);
  end;
  LegacyGroup := ExpandConstant('{commonprograms}\7arf');
  if DirExists(LegacyGroup) then begin
    DeleteFile(LegacyGroup + '\7arf.lnk');
    DeleteFile(LegacyGroup + '\Araglyph.lnk');
    RemoveDir(LegacyGroup);
  end;
  LegacyDesktop := ExpandConstant('{commondesktop}\7arf.lnk');
  if FileExists(LegacyDesktop) then DeleteFile(LegacyDesktop);
  LegacyUserDesktop := ExpandConstant('{userdesktop}\7arf.lnk');
  if FileExists(LegacyUserDesktop) then DeleteFile(LegacyUserDesktop);
end;

function VerifyUserProfile(Bits: String): Integer;
var
  Attempt: Integer;
begin
  { A new process gets a fresh TSF profile manager if the user's cache is stale. }
  for Attempt := 1 to 5 do begin
    Result := RunTool(ExpandConstant('{app}\probe')+Bits+'.exe','',True);
    if (Result <> ProfileLookupFailed) or (Attempt = 5) then Exit;
    Log('Araglyph waiting for Windows to refresh the user profile');
    Sleep(150 * Attempt);
  end;
end;

function CheckStagedService: String; forward;
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code, WaitTry: Integer;
  AppExe, LegacyExe: String;
  Leg64, Leg32: Boolean;
begin
  NeedsRestart := False;
  Result := '';
  if CompareText(ExpandConstant('{app}'),ExpandConstant('{autopf}\Araglyph'))<>0 then begin
    Result := 'Please use the default Araglyph installation folder.'; Exit;
  end;
  AppExe := ExpandConstant('{app}\Araglyph.exe');
  if FileExists(ExpandConstant('{app}\araglyph-helper.exe')) then begin
    RunTool(ExpandConstant('{app}\araglyph-helper.exe'), 'ai-stop', True);
    for WaitTry := 0 to 30 do begin
      if not InUse(ExpandConstant('{app}\araglyph-helper.exe')) then Break;
      Sleep(100);
    end;
  end;
  if FileExists(AppExe) then begin
    RunTool(AppExe, '--exit', True);
    for WaitTry := 0 to 30 do begin
      if not InUse(AppExe) then Break;
      Sleep(100);
    end;
  end;
  LegacyExe := ExpandConstant('{autopf}\7arf\7arf.exe');
  if FileExists(LegacyExe) then begin
    RunTool(LegacyExe, '--exit', True);
    for WaitTry := 0 to 30 do begin
      if not InUse(LegacyExe) then Break;
      Sleep(100);
    end;
  end;
  Existing := RegKeyExists(HKLM64,TipKey);
  PrevDll64 := '';
  PrevDll32 := '';
  WasLegacy7arf := False;
  if Existing then begin
    if not OwnedAny(HKLM64,'64',PrevDll64,Leg64) or not OwnedAny(HKLM32,'32',PrevDll32,Leg32) then begin
      Result := 'Existing registration is incomplete or points elsewhere. Repair the existing installation first.'; Exit;
    end;
    WasLegacy7arf := Leg64 or Leg32;
    if InUse(AppExe) or InUse(LegacyExe) then begin
      Result := 'Could not close the running settings window. Please close it and retry.'; Exit;
    end;
  end else if RegKeyExists(HKLM64,ClassKey) or RegKeyExists(HKLM32,ClassKey) then begin
    Result := 'An unrelated class registration was found. Nothing was replaced.'; Exit;
  end;
  ExtractTemporaryFile('araglyph-helper.exe');
  Code := RunTool(ExpandConstant('{tmp}\araglyph-helper.exe'),'preflight',True);
  if Code<>0 then Result := Format('Araglyph standalone engine self-check failed (0x%.8x). Setup cannot continue.',[Code]);
  if Result='' then Result := CheckStagedService;
end;

procedure UndoProfile;
var
  Code: Integer;
begin
  if Listed then begin
    Code := RunTool(ExpandConstant('{app}\araglyph-helper.exe'),'disable',True);
    if Code<>0 then RaiseException(Format('Cannot undo the Araglyph switcher entry (0x%.8x).',[Code]));
    Listed := False;
  end;
  if Created then begin
    Code := Helper('unregister');
    if Code<>0 then RaiseException(Format('Araglyph registration rollback failed (0x%.8x).',[Code]));
    Created := False;
  end;
end;

procedure RevertStaging;
var
  I: Integer;
  Dest: String;
begin
  if not Staged then Exit;
  UndoProfile;
  if Existing and (PrevDll64 <> '') and (PrevDll32 <> '') then begin
    RegWriteStringValue(HKLM64,ClassKey+'\InprocServer32','',PrevDll64);
    RegWriteStringValue(HKLM32,ClassKey+'\InprocServer32','',PrevDll32);
    if WasLegacy7arf and FileExists(ExpandConstant('{app}\araglyph-helper.exe')) then
      Helper(Format('restore-legacy "%s"', [PrevDll64]));
  end;
  if not Existing then begin
    if RegKeyExists(HKLM64,ClassKey) then RegDeleteKeyIncludingSubkeys(HKLM64,ClassKey);
    if RegKeyExists(HKLM32,ClassKey) then RegDeleteKeyIncludingSubkeys(HKLM32,ClassKey);
  end;
  for I := 0 to StagedCount-1 do begin
    Dest := ExpandConstant('{app}\')+Names[I];
    if MovedAside[I] <> '' then begin
      DeleteFile(Dest);
      RenameFile(MovedAside[I], Dest);
    end else if BackedUp[I] then begin
      if not FileCopy(ExpandConstant('{tmp}\old-')+ExtractFileName(Names[I]),Dest,False) then
        Log('Araglyph restore failed: ' + Names[I]);
    end else if FileExists(Dest) then begin
      DeleteFile(Dest);
    end;
  end;
  if not AppDirExisted then begin
    RemoveDir(ExpandConstant('{app}\data'));
    RemoveDir(ExpandConstant('{app}'));
  end;
  Staged := False;
  Log('Araglyph staging rollback completed');
end;

function CheckStagedService: String;
var
  Code, I: Integer;
  Stage, Dest, Aside, DataDir, SourceFile, RegVerb: String;
begin
  Result := '';
  Names[0] := 'araglyph-helper.exe';
  Names[1] := '{#Dll64}';
  Names[2] := '{#Dll32}';
  Names[3] := 'probe64.exe';
  Names[4] := 'probe32.exe';
  Names[5] := 'Araglyph.exe';
  Names[6] := 'data\lexicon.tsv';
  Names[7] := 'data\bigrams.tsv';
  AppDirExisted := DirExists(ExpandConstant('{app}'));
  if not AppDirExisted and not CreateDir(ExpandConstant('{app}')) then begin
    Result := 'Cannot create Araglyph directory.'; Exit;
  end;
  DataDir := ExpandConstant('{app}\data');
  if not DirExists(DataDir) and not CreateDir(DataDir) then begin
    Result := 'Cannot create the Araglyph data folder.'; Exit;
  end;
  Staged := True;
  StagedCount := 0;
  try
  for I := 0 to 7 do begin
    BackedUp[I] := False;
    MovedAside[I] := '';
    Dest := ExpandConstant('{app}\')+Names[I];
    if I>0 then ExtractTemporaryFile(ExtractFileName(Names[I]));
    SourceFile := ExpandConstant('{tmp}\') + ExtractFileName(Names[I]);
    if FileExists(Dest) then begin
      if InUse(Dest) then begin
        Aside := Format('%s.prev.%u', [Dest, GetTickCount + I]);
        if not RenameFile(Dest, Aside) then RaiseException('Cannot move in-use file aside: '+Dest);
        MovedAside[I] := Aside;
      end else begin
        if not FileCopy(Dest,ExpandConstant('{tmp}\old-')+ExtractFileName(Names[I]),False) then
          RaiseException('Cannot back up '+Dest);
        BackedUp[I] := True;
      end;
    end;
    StagedCount := I+1;
    if not FileCopy(SourceFile,Dest,False) then RaiseException('Cannot stage '+Dest);
    if GetSHA256OfFile(SourceFile) <> GetSHA256OfFile(Dest) then
      RaiseException('Package verification failed for ' + Names[I]);
    Log('Araglyph verified ' + Names[I] + ' SHA256=' + GetSHA256OfFile(Dest));
  end;
  if not RegWriteStringValue(HKLM64,ClassKey+'\InprocServer32','',ExpandConstant('{app}\{#Dll64}')) or
     not RegWriteStringValue(HKLM64,ClassKey+'\InprocServer32','ThreadingModel','Apartment') or
     not RegWriteStringValue(HKLM32,ClassKey+'\InprocServer32','',ExpandConstant('{app}\{#Dll32}')) or
     not RegWriteStringValue(HKLM32,ClassKey+'\InprocServer32','ThreadingModel','Apartment') then
    RaiseException('Cannot write Araglyph COM registration.');
  Stage := 'Araglyph TSF profile registration';
  RegVerb := 'register';
  if Existing then RegVerb := 'register --upgrade';
  Code := Helper(RegVerb);
  Created := (Code=0) and not Existing;
#ifdef RollbackTest
  if Code=0 then begin Stage := 'forced rollback test'; Code := 12345; end;
#endif
  if Code=0 then begin
    Stage := 'Windows input switcher entry';
    Code := RunTool(ExpandConstant('{app}\araglyph-helper.exe'),'enable',True);
    Listed := (Code=0) and not Existing;
  end;
  if Code=0 then begin
    Stage := '64-bit COM, TSF, user profile and engine verification';
    Code := VerifyUserProfile('64');
  end;
  if Code=0 then begin
    Stage := '32-bit COM, TSF, user profile and engine verification';
    Code := VerifyUserProfile('32');
  end;
  if Code<>0 then begin
    if Code = ProfileLookupFailed then
      Result := Format('Windows could not resolve the Araglyph profile during %s (GetProfile 0x80004005). Setup cannot continue.',[Stage])
    else
      Result := Format('Araglyph failed during %s (0x%.8x). Setup cannot continue.',[Stage,Code]);
  end;
  except
    Result := GetExceptionMessage;
  end;
  if Result<>'' then RevertStaging;
end;

procedure CurStepChanged(Step: TSetupStep);
var
  MigrateCode: Integer;
begin
  if Step=ssPostInstall then begin
    Created := False;
    Staged := False;
    Listed := False;
    CleanupOldDllsIn(ExpandConstant('{app}'), 'araglyph*.dll*', '{#Dll64}', '{#Dll32}', False);
    MigrateCode := RunTool(ExpandConstant('{app}\araglyph-helper.exe'), 'migrate-user', True);
    if MigrateCode <> 0 then
      Log(Format('Araglyph migrate-user returned 0x%.8x (non-fatal)', [MigrateCode]));
    CleanupLegacy7arf;
  end;
end;

procedure DeinitializeSetup;
begin
  RevertStaging;
end;

function NeedRestart: Boolean;
begin
  Result := False;
end;

function InitializeUninstall: Boolean;
var
  P64, P32: String;
  Leg64, Leg32: Boolean;
begin
  LockedNotice := '';
  if RegKeyExists(HKLM64,ClassKey) or RegKeyExists(HKLM32,ClassKey) then begin
    Result := OwnedAny(HKLM64,'64',P64,Leg64) and OwnedAny(HKLM32,'32',P32,Leg32);
    if not Result then
      MsgBox('Registration differs from this installation. Run Repair Araglyph first.',mbError,MB_OK);
  end else
    Result := True;
end;

procedure CurUninstallStepChanged(Step:TUninstallStep);
var
  Code, WaitTry: Integer;
  AppExe, UserDataDir, LegacyDataDir: String;
begin
  if Step=usUninstall then begin
    if FileExists(ExpandConstant('{app}\araglyph-helper.exe')) then begin
      RunTool(ExpandConstant('{app}\araglyph-helper.exe'), 'ai-stop', False);
      Sleep(150);
    end;
    AppExe := ExpandConstant('{app}\Araglyph.exe');
    if FileExists(AppExe) then begin
      RunTool(AppExe,'--exit',False);
      for WaitTry := 0 to 30 do begin
        if not InUse(AppExe) then Break;
        Sleep(100);
      end;
    end;
    if RegKeyExists(HKLM64,TipKey) then begin
      Code := Helper('disable');
      if Code<>0 then Log(Format('Araglyph disable returned 0x%.8x (continuing unregister)',[Code]));
      Code := Helper('unregister');
      if Code<>0 then RaiseException(Format('Araglyph could not unregister its profile (0x%.8x).',[Code]));
    end;
    { Give Windows COM a brief moment to release unloaded DLLs before file removal. }
    Sleep(250);
    CleanupOldDllsIn(ExpandConstant('{app}'), 'araglyph*.dll*', '', '', True);
  end else if Step=usPostUninstall then begin
    CleanupOldDllsIn(ExpandConstant('{app}'), 'araglyph*.dll*', '', '', False);
    RemoveDir(ExpandConstant('{app}\data'));
    RemoveDir(ExpandConstant('{app}'));
    if not UninstallSilent then begin
      if MsgBox('Also remove your personal Araglyph settings, custom vocabulary, shortcuts, and learned choices?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then begin
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Araglyph');
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\7arf');
        UserDataDir := ExpandConstant('{localappdata}\Araglyph');
        if DirExists(UserDataDir) then
          DelTree(UserDataDir, True, True, True);
        LegacyDataDir := ExpandConstant('{localappdata}\7arf');
        if DirExists(LegacyDataDir) then
          DelTree(LegacyDataDir, True, True, True);
      end;
      if LockedNotice <> '' then begin
        MsgBox('Araglyph has been unregistered and removed without requiring a restart.' + #13#10 + #13#10 +
               'An open desktop app was still holding these unloaded file(s):' + #13#10 + LockedNotice + #13#10 + #13#10 +
               'They were moved out of Program Files and will be removed automatically when those apps close or on your next normal restart.',
               mbInformation, MB_OK);
      end;
    end;
  end;
end;

function UninstallNeedRestart: Boolean;
begin
  Result := False;
end;
