[Setup]
AppId={{407E344C-E3B3-4420-A3AA-F7144C520350}
AppName=Araglyph Language Pack
AppPublisher=I.Y. (Nin9sKi)
AppVersion=1.0.0
DefaultDirName={autopf}\Araglyph\LanguagePack
DisableDirPage=yes
UsePreviousAppDir=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\target\packages\LanguagePack
OutputBaseFilename=Araglyph-Language-Pack
SetupIconFile=..\assets\araglyph.ico
Compression=none
DiskSpanning=yes
DiskSliceSize=1900000000
WizardStyle=modern
RestartIfNeededByRun=no
[Files]
Source: "..\target\language-pack\llama-completion.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\language-pack\*.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\language-pack\*LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\language-pack\Qwen3-4B-Q4_K_M.gguf"; DestDir: "{app}"; Flags: ignoreversion
