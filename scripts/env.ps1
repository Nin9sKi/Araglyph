$ErrorActionPreference='Stop'
$root = Split-Path $PSScriptRoot
$env:RUSTUP_TOOLCHAIN='stable-x86_64-pc-windows-gnu'
$env:CARGO_HOME=Join-Path $root 'target\cargo-home'
$bin = Get-ChildItem -Path "$env:USERPROFILE\AppData\Local\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW.UCRT_*\*\bin" -Directory | Sort-Object Name | Select-Object -Last 1
if (!$bin) {throw 'LLVM-MinGW UCRT required'}
$sysroot = if (Get-Command rtk -ErrorAction SilentlyContinue) { & rtk bypass rustc --print sysroot } else { & rustc --print sysroot }
$hostTools = "$sysroot\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
# Keep LLVM-MinGW before rustc self-contained tools so llvm-dlltool handles windows-sys import libs cleanly.
$env:PATH="$($bin.FullName);$hostTools;$env:PATH"
$env:CARGO_TARGET_I686_PC_WINDOWS_GNULLVM_LINKER='i686-w64-mingw32-clang.exe'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER='x86_64-w64-mingw32-clang.exe'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$hostTools\x86_64-w64-mingw32-gcc.exe"
$env:CC_x86_64_pc_windows_gnullvm='x86_64-w64-mingw32-clang.exe'
$env:CXX_x86_64_pc_windows_gnullvm='x86_64-w64-mingw32-clang++.exe'
$env:AR_x86_64_pc_windows_gnullvm='llvm-ar.exe'
$x86='i686-pc-windows-gnullvm'
$x64='x86_64-pc-windows-gnullvm'

# Build local HLSL shader compiler shim backed by Windows' d3dcompiler_47.dll for GPUI D3D11 shaders.
$fxcShim = Join-Path $root 'target\fxc_shim.exe'
$fxcSrc = Join-Path $root 'tools\fxc_shim.rs'
if ((Test-Path $fxcSrc) -and (!(Test-Path $fxcShim) -or (Get-Item $fxcSrc).LastWriteTime -gt (Get-Item $fxcShim).LastWriteTime)) {
    New-Item -ItemType Directory -Force -Path (Split-Path $fxcShim) | Out-Null
    & rustc --target $x64 -C linker=x86_64-w64-mingw32-clang.exe -O $fxcSrc -o $fxcShim
    if ($LASTEXITCODE) { throw 'Failed to compile fxc_shim.exe' }
}
if (Test-Path $fxcShim) {
    $env:GPUI_FXC_PATH = $fxcShim
}
