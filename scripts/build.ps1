param([switch]$Fetch,[switch]$Interactive)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    . "$PSScriptRoot\env.ps1"
    $hasRtk = [bool](Get-Command rtk -ErrorAction SilentlyContinue)
    function Invoke-Cargo([string[]]$CargoArgs, [switch]$Bypass) {
        if ($hasRtk) {
            if ($Bypass) { & rtk bypass cargo @CargoArgs } else { & rtk cargo @CargoArgs }
        } else {
            & cargo @CargoArgs
        }
    }
    if ($Fetch) {
        Invoke-Cargo @('fetch', '--locked')
        if ($LASTEXITCODE) {throw 'Cargo fetch failed'}
    }
    # Build lean 64-bit standalone TSF DLL and helper CLIs without GPUI overhead.
    Invoke-Cargo @('build', '--locked', '--offline', '--release', '--target', $x64, '--lib', '--bin', '7arf-check', '--bin', 'registered-probe', '--bin', 'profile-trial')
    if ($LASTEXITCODE) {throw 'x64 core build failed'}
    # Build GPU-accelerated GPUI desktop application (7arf.exe).
    Invoke-Cargo @('build', '--locked', '--offline', '--release', '--target', $x64, '--bin', '7arf', '--features', 'gui')
    if ($LASTEXITCODE) {throw 'x64 GPUI app build failed'}
    # Build lean 32-bit standalone TSF DLL and 32-bit verification probes.
    Invoke-Cargo @('build', '--locked', '--offline', '--release', '--target', $x86, '--lib', '--bin', '7arf-check', '--bin', 'registered-probe')
    if ($LASTEXITCODE) {throw 'x86 build failed'}
    foreach ($arch in $x86,$x64) {
        Invoke-Cargo -Bypass @('test', '--locked', '--offline', '--release', '--target', $arch, '--lib')
        if ($LASTEXITCODE) {throw "$arch tests failed"}
        if ($Interactive) {
            Invoke-Cargo -Bypass @('test', '--locked', '--offline', '--release', '--target', $arch, '--lib', 'private_document', '--', '--ignored', '--nocapture')
            if ($LASTEXITCODE) {throw "$arch RichEdit test failed"}
        }
    }
    # Run standalone offline engine benchmark & smoke verification on both architectures.
    foreach ($arch in $x86,$x64) {
        & "target\$arch\release\7arf-check.exe"
        if ($LASTEXITCODE) {throw "$arch engine check failed"}
    }
    if (Test-Path dist) { Remove-Item -LiteralPath dist -Recurse -Force }
    $compiler="$env:USERPROFILE\AppData\Local\Programs\Inno Setup 6\ISCC.exe"
    & $compiler /Qp installer\7arf.iss
    if ($LASTEXITCODE) {throw 'Setup compilation failed'}
    $release=New-Item -ItemType Directory -Force -Path dist\bin
    $dataOut=New-Item -ItemType Directory -Force -Path dist\data
    Copy-Item -LiteralPath 'data\lexicon.tsv' -Destination $dataOut.FullName
    Copy-Item -LiteralPath 'data\bigrams.tsv' -Destination $dataOut.FullName
    Copy-Item -LiteralPath 'LICENSE' -Destination 'dist\LICENSE'
    Copy-Item -LiteralPath 'THIRD_PARTY_LICENSES.md' -Destination 'dist\THIRD_PARTY_LICENSES.md'
    foreach($name in '7arf.exe','profile-trial.exe','7arf-check.exe'){
        Copy-Item -LiteralPath "target\$x64\release\$name" -Destination $release.FullName
    }
    foreach($bits in 32,64) {
        $arch=if($bits -eq 32){$x86}else{$x64}
        Copy-Item -LiteralPath "target\$arch\release\sevenarf.dll" -Destination "$release\sevenarf$bits-020.dll"
        Copy-Item -LiteralPath "target\$arch\release\registered-probe.exe" -Destination "$release\probe$bits.exe"
    }
    $root=(Resolve-Path -LiteralPath dist).Path
    @((Get-Item -LiteralPath 'dist\7arf-Setup-0.2.0.exe'), (Get-Item -LiteralPath 'dist\LICENSE'), (Get-Item -LiteralPath 'dist\THIRD_PARTY_LICENSES.md')) + @(Get-ChildItem -LiteralPath $release.FullName -File) + @(Get-ChildItem -LiteralPath $dataOut.FullName -File) |
        Sort-Object FullName | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.FullName.Substring($root.Length+1).Replace('\','/'))" } |
        Set-Content -LiteralPath dist\SHA256SUMS -Encoding ascii
} finally {
    Pop-Location
}
