#define Version "0.2.0"
#define Dll64 "sevenarf64-020.dll"
#define Dll32 "sevenarf32-020.dll"
#define B64 "..\target\x86_64-pc-windows-gnullvm\release\"
#define B32 "..\target\i686-pc-windows-gnullvm\release\"
#define Key "Software\Classes\CLSID\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"
[Setup]
AppId={{40964438-57B6-4312-BBA0-8CA84C9C4F25}
AppName=7arf
AppVersion={#Version}
AppPublisher=I.Y. (Nin9sKi)
AppPublisherURL=https://github.com/Nin9sKi
AppSupportURL=https://github.com/Nin9sKi
AppVerName=7arf {#Version}
VersionInfoVersion={#Version}.0
VersionInfoCompany=I.Y. (Nin9sKi)
VersionInfoProductName=7arf
VersionInfoDescription=7arf Setup — Standalone Franco-Arabic Input
VersionInfoCopyright=Copyright (c) 2026 I.Y. (Nin9sKi). All rights reserved.
VersionInfoOriginalFileName=7arf-Setup.exe
LicenseFile=..\LICENSE
DefaultDirName={autopf}\7arf
DefaultGroupName=7arf
DisableDirPage=yes
DisableProgramGroupPage=yes
UsePreviousAppDir=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\dist
OutputBaseFilename=7arf-Setup

SetupIconFile=..\assets\7arf.ico
UninstallDisplayIcon={app}\7arf.exe
UninstallDisplayName=7arf
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
RestartIfNeededByRun=no
SetupLogging=yes
UninstallLogging=yes
#ifdef Sign
SignTool=sevenarf
SignedUninstaller=yes
#endif
[Tasks]
Name: "desktop"; Description: "Create a desktop shortcut"; Flags: unchecked
[Files]
Source: "{#B64}profile-trial.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#B64}7arf.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#B64}sevenarf.dll"; DestDir: "{app}"; DestName: "{#Dll64}"; Flags: ignoreversion; BeforeInstall: ClearIfLocked('{#Dll64}')
Source: "{#B32}sevenarf.dll"; DestDir: "{app}"; DestName: "{#Dll32}"; Flags: ignoreversion; BeforeInstall: ClearIfLocked('{#Dll32}')
Source: "{#B64}registered-probe.exe"; DestDir: "{app}"; DestName: "probe64.exe"; Flags: ignoreversion
Source: "{#B32}registered-probe.exe"; DestDir: "{app}"; DestName: "probe32.exe"; Flags: ignoreversion
Source: "..\data\lexicon.tsv"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\data\bigrams.tsv"; DestDir: "{app}\data"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_LICENSES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\USER_GUIDE.md"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\7arf"; Filename: "{app}\7arf.exe"
Name: "{autodesktop}\7arf"; Filename: "{app}\7arf.exe"; Tasks: desktop
[Registry]
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"; Flags: uninsdeletekeyifempty
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}"; Flags: uninsdeletekeyifempty
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\{#Dll64}"; Flags: uninsdeletekey
Root: HKLM64; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\{#Dll32}"; Flags: uninsdeletekey
Root: HKLM32; Subkey: "Software\Classes\CLSID\{{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "7arf"; Flags: dontcreatekey uninsdeletevalue
[Code]
const
  ClassKey = '{#Key}';
  TipKey = 'Software\Microsoft\CTF\TIP\{DBCC6B67-30A1-4F02-805B-9CEBB039CEB3}';
  MOVEFILE_DELAY_UNTIL_REBOOT = $4;
  ProfileLookupFailed = -2147178730; { 0x8004A716, GetProfile returned E_FAIL }
var
  Existing, Created, Staged, Listed: Boolean;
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
    Report := AddBackslash(GetEnv('TEMP')) + '7arf-' + ExtractFileName(ExpandConstant('{tmp}')) + '-' + IntToStr(GetTickCount) + '.log'
  else begin
    Report := ExpandConstant('{tmp}\7arf-helper.log');
    DeleteFile(Report);
  end;
  if Params <> '--exit' then
    Args := Trim(Params + ' --log "' + Report + '"');
  Log(Format('7arf launching %s %s originalUser=%d',[Path,Params,Ord(UserMode)]));
  if UserMode then
    Started := ExecAsOriginalUser(Path,Args,ExtractFileDir(Path),SW_HIDE,ewWaitUntilTerminated,Code)
  else
    Started := Exec(Path,Args,ExtractFileDir(Path),SW_HIDE,ewWaitUntilTerminated,Code);
  if LoadStringFromFile(Report, Detail) then begin
    Log('7arf helper: ' + Trim(String(Detail)));
    if not UserMode then DeleteFile(Report);
  end;
  Log(Format('7arf %s %s started=%d code=%.8x',[ExtractFileName(Path),Params,Ord(Started),Code]));
  if not Started and (Code=0) then Code := -1;
  Result := Code;
end;

function Profile(Verb: String): Integer;
begin
  Result := RunTool(ExpandConstant('{app}\profile-trial.exe'),Verb,False);
end;

function OwnedAny(View: Integer; Bits: String; var CurrentPath: String): Boolean;
var
  Prefix, Path: String;
begin
  Result := False;
  CurrentPath := '';
  if not RegQueryStringValue(View,ClassKey+'\InprocServer32','',Path) then Exit;
  Prefix := ExpandConstant('{app}\sevenarf')+Bits;
  if (Length(Path) >= Length(Prefix) + 4) and
     (CompareText(Copy(Path, 1, Length(Prefix)), Prefix) = 0) and
     (CompareText(Copy(Path, Length(Path) - 3, 4), '.dll') = 0) then begin
    CurrentPath := Path;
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
  DestPath := Format('%s\7arf-old-%u-%s', [DestDir, GetTickCount, ExtractFileName(FullPath)]);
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
  Helper, OutFile, CmdArgs: String;
  Code: Integer;
  Content: AnsiString;
begin
  Result := '';
  Helper := ExpandConstant('{app}\profile-trial.exe');
  if not FileExists(Helper) then Exit;
  OutFile := ExpandConstant('{tmp}\7arf-locks.txt');
  DeleteFile(OutFile);
  CmdArgs := Format('check-locks --out "%s" "%s"', [OutFile, FullPath]);
  if Exec(Helper, CmdArgs, ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) then begin
    if FileExists(OutFile) and LoadStringFromFile(OutFile, Content) then begin
      Result := Trim(String(Content));
      StringChangeEx(Result, #13#10, ', ', True);
    end;
    DeleteFile(OutFile);
  end;
end;

procedure CleanupOldDlls(Keep64, Keep32: String; RecordLocks: Boolean);
var
  FindRec: TFindRec;
  Dir, Full, Base, Holders: String;
begin
  Dir := ExpandConstant('{app}\');
  if FindFirst(Dir + 'sevenarf*.dll*', FindRec) then begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0 then begin
          Base := FindRec.Name;
          if (CompareText(Base, Keep64) <> 0) and (CompareText(Base, Keep32) <> 0) then begin
            Full := Dir + Base;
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

function VerifyUserProfile(Bits: String): Integer;
var
  Attempt: Integer;
begin
  { A new process gets a fresh TSF profile manager if the user's cache is stale. }
  for Attempt := 1 to 5 do begin
    Result := RunTool(ExpandConstant('{app}\probe')+Bits+'.exe','',True);
    if (Result <> ProfileLookupFailed) or (Attempt = 5) then Exit;
    Log('7arf waiting for Windows to refresh the user profile');
    Sleep(150 * Attempt);
  end;
end;

function CheckStagedService: String; forward;
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code, WaitTry: Integer;
  AppExe: String;
begin
  NeedsRestart := False;
  Result := '';
  if CompareText(ExpandConstant('{app}'),ExpandConstant('{autopf}\7arf'))<>0 then begin
    Result := 'Please use the default 7arf installation folder.'; Exit;
  end;
  AppExe := ExpandConstant('{app}\7arf.exe');
  if FileExists(AppExe) then begin
    RunTool(AppExe, '--exit', True);
    for WaitTry := 0 to 30 do begin
      if not InUse(AppExe) then Break;
      Sleep(100);
    end;
  end;
  Existing := RegKeyExists(HKLM64,TipKey);
  PrevDll64 := '';
  PrevDll32 := '';
  if Existing then begin
    if not OwnedAny(HKLM64,'64',PrevDll64) or not OwnedAny(HKLM32,'32',PrevDll32) then begin
      Result := 'Existing 7arf registration is incomplete or points elsewhere. Use Repair 7arf before reinstalling.'; Exit;
    end;
    if InUse(AppExe) then begin
      Result := 'Could not close the running 7arf settings window. Please close it and retry.'; Exit;
    end;
  end else if RegKeyExists(HKLM64,ClassKey) or RegKeyExists(HKLM32,ClassKey) then begin
    Result := 'An unrelated 7arf class registration was found. Nothing was replaced.'; Exit;
  end;
  ExtractTemporaryFile('profile-trial.exe');
  Code := RunTool(ExpandConstant('{tmp}\profile-trial.exe'),'preflight',True);
  if Code<>0 then Result := Format('7arf standalone engine self-check failed (0x%.8x). Setup cannot continue.',[Code]);
  if Result='' then Result := CheckStagedService;
end;

procedure UndoProfile;
var
  Code: Integer;
begin
  if Listed then begin
    Code := RunTool(ExpandConstant('{app}\profile-trial.exe'),'disable',True);
    if Code<>0 then RaiseException(Format('Cannot undo the 7arf switcher entry (0x%.8x).',[Code]));
    Listed := False;
  end;
  if Created then begin
    Code := Profile('unregister');
    if Code<>0 then RaiseException(Format('7arf registration rollback failed (0x%.8x).',[Code]));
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
        Log('7arf restore failed: ' + Names[I]);
    end else if FileExists(Dest) then begin
      DeleteFile(Dest);
    end;
  end;
  if not Existing then begin
    RemoveDir(ExpandConstant('{app}\data'));
    RemoveDir(ExpandConstant('{app}'));
  end;
  Staged := False;
  Log('7arf staging rollback completed');
end;

function CheckStagedService: String;
var
  Code, I: Integer;
  Stage, Dest, Aside, DataDir, SourceFile, RegVerb: String;
begin
  Result := '';
  Names[0] := 'profile-trial.exe';
  Names[1] := '{#Dll64}';
  Names[2] := '{#Dll32}';
  Names[3] := 'probe64.exe';
  Names[4] := 'probe32.exe';
  Names[5] := '7arf.exe';
  Names[6] := 'data\lexicon.tsv';
  Names[7] := 'data\bigrams.tsv';
  if not DirExists(ExpandConstant('{app}')) and not CreateDir(ExpandConstant('{app}')) then begin
    Result := 'Cannot create 7arf directory.'; Exit;
  end;
  DataDir := ExpandConstant('{app}\data');
  if not DirExists(DataDir) and not CreateDir(DataDir) then begin
    Result := 'Cannot create the 7arf data folder.'; Exit;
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
    Log('7arf verified ' + Names[I] + ' SHA256=' + GetSHA256OfFile(Dest));
  end;
  if not RegWriteStringValue(HKLM64,ClassKey+'\InprocServer32','',ExpandConstant('{app}\{#Dll64}')) or
     not RegWriteStringValue(HKLM64,ClassKey+'\InprocServer32','ThreadingModel','Apartment') or
     not RegWriteStringValue(HKLM32,ClassKey+'\InprocServer32','',ExpandConstant('{app}\{#Dll32}')) or
     not RegWriteStringValue(HKLM32,ClassKey+'\InprocServer32','ThreadingModel','Apartment') then
    RaiseException('Cannot write 7arf COM registration.');
  Stage := '7arf TSF profile registration';
  RegVerb := 'register';
  if Existing then RegVerb := 'register --upgrade';
  Code := Profile(RegVerb);
  Created := (Code=0) and not Existing;
  if Code=0 then begin
    Stage := 'Windows input switcher entry';
    Code := RunTool(ExpandConstant('{app}\profile-trial.exe'),'enable',True);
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
      Result := Format('Windows could not resolve the 7arf profile during %s (GetProfile 0x80004005). Setup cannot continue.',[Stage])
    else
      Result := Format('7arf failed during %s (0x%.8x). Setup cannot continue.',[Stage,Code]);
  end;
  except
    Result := GetExceptionMessage;
  end;
  if Result<>'' then RevertStaging;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step=ssPostInstall then begin
    Created := False;
    Staged := False;
    Listed := False;
    CleanupOldDlls('{#Dll64}', '{#Dll32}', False);
    { Remove obsolete legacy files when upgrading from 0.1.x }
    if FileExists(ExpandConstant('{app}\THIRD_PARTY_NOTICES.txt')) then
      DeleteFile(ExpandConstant('{app}\THIRD_PARTY_NOTICES.txt'));
    if FileExists(ExpandConstant('{app}\engine.sha256')) then
      DeleteFile(ExpandConstant('{app}\engine.sha256'));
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
begin
  LockedNotice := '';
  if RegKeyExists(HKLM64,ClassKey) or RegKeyExists(HKLM32,ClassKey) then begin
    Result := OwnedAny(HKLM64,'64',P64) and OwnedAny(HKLM32,'32',P32);
    if not Result then
      MsgBox('Registration differs from this installation. Run Repair 7arf first.',mbError,MB_OK);
  end else
    Result := True;
end;

procedure CurUninstallStepChanged(Step:TUninstallStep);
var
  Code, WaitTry: Integer;
  AppExe, UserDataDir: String;
begin
  if Step=usUninstall then begin
    AppExe := ExpandConstant('{app}\7arf.exe');
    if FileExists(AppExe) then begin
      RunTool(AppExe,'--exit',False);
      for WaitTry := 0 to 30 do begin
        if not InUse(AppExe) then Break;
        Sleep(100);
      end;
    end;
    if RegKeyExists(HKLM64,TipKey) then begin
      Code := Profile('disable');
      if Code<>0 then Log(Format('7arf disable returned 0x%.8x (continuing unregister)',[Code]));
      Code := Profile('unregister');
      if Code<>0 then RaiseException(Format('7arf could not unregister its profile (0x%.8x).',[Code]));
    end;
    { Give Windows COM a brief moment to release unloaded DLLs before file removal. }
    Sleep(250);
    CleanupOldDlls('', '', True);
  end else if Step=usPostUninstall then begin
    CleanupOldDlls('', '', False);
    RemoveDir(ExpandConstant('{app}\data'));
    RemoveDir(ExpandConstant('{app}'));
    if not UninstallSilent then begin
      if MsgBox('Also remove your personal 7arf settings, custom vocabulary, and learned choices?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then begin
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\7arf');
        UserDataDir := ExpandConstant('{localappdata}\7arf');
        if DirExists(UserDataDir) then
          DelTree(UserDataDir, True, True, True);
      end;
      if LockedNotice <> '' then begin
        MsgBox('7arf has been unregistered and removed without requiring a restart.' + #13#10 + #13#10 +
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
