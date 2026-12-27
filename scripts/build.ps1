param([switch]$Fetch,[switch]$Interactive)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    . "$PSScriptRoot\env.ps1"
    if ($Fetch) {
        & cargo fetch --locked
        if ($LASTEXITCODE) {throw 'Cargo fetch failed'}
    }
    # Build lean 64-bit standalone TSF DLL and helper CLIs without GPUI overhead.
    & cargo build --locked --offline --release --target $x64 --lib --bin araglyph-check --bin araglyph-probe --bin araglyph-helper
    if ($LASTEXITCODE) {throw 'x64 core build failed'}
    # Build GPU-accelerated GPUI desktop application (Araglyph.exe).
    & cargo build --locked --offline --release --target $x64 --bin Araglyph --features gui
    if ($LASTEXITCODE) {throw 'x64 GPUI app build failed'}
    # Build lean 32-bit standalone TSF DLL and 32-bit verification probes.
    & cargo build --locked --offline --release --target $x86 --lib --bin araglyph-check --bin araglyph-probe
    if ($LASTEXITCODE) {throw 'x86 build failed'}
    foreach ($arch in $x86,$x64) {
        & cargo test --locked --offline --release --target $arch --lib
        if ($LASTEXITCODE) {throw "$arch tests failed"}
        & cargo test --locked --offline --release --target $arch --test suggestions
        if ($LASTEXITCODE) {throw "$arch ranking tests failed"}
        if ($Interactive) {
            & cargo test --locked --offline --release --target $arch --lib private_document -- --ignored --nocapture
            if ($LASTEXITCODE) {throw "$arch RichEdit test failed"}
        }
    }
    # Run standalone offline engine benchmark & smoke verification on both architectures.
    foreach ($arch in $x86,$x64) {
        & "target\$arch\release\araglyph-check.exe"
        if ($LASTEXITCODE) {throw "$arch engine check failed"}
    }
    if (Test-Path 'dist') { Remove-Item -Recurse -Force 'dist' }
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    $compiler="$env:USERPROFILE\AppData\Local\Programs\Inno Setup 6\ISCC.exe"
    & $compiler /Qp installer\araglyph.iss
    if ($LASTEXITCODE) {throw 'Setup compilation failed'}
    Copy-Item -LiteralPath 'dist\Araglyph-Setup.exe' -Destination 'dist\Araglyph-Setup-0.4.2.exe' -Force
    $release=New-Item -ItemType Directory -Force -Path dist\bin
    $dataOut=New-Item -ItemType Directory -Force -Path dist\data
    Copy-Item -LiteralPath 'data\lexicon.tsv' -Destination $dataOut.FullName
    Copy-Item -LiteralPath 'data\bigrams.tsv' -Destination $dataOut.FullName
    Copy-Item -LiteralPath 'LICENSE' -Destination 'dist\LICENSE'
    Copy-Item -LiteralPath 'THIRD_PARTY_LICENSES.md' -Destination 'dist\THIRD_PARTY_LICENSES.md'
    foreach($name in 'Araglyph.exe','araglyph-helper.exe','araglyph-check.exe'){
        Copy-Item -LiteralPath "target\$x64\release\$name" -Destination $release.FullName
    }
    foreach($bits in 32,64) {
        $arch=if($bits -eq 32){$x86}else{$x64}
        Copy-Item -LiteralPath "target\$arch\release\araglyph.dll" -Destination "$release\araglyph$bits-042.dll"
        Copy-Item -LiteralPath "target\$arch\release\araglyph-probe.exe" -Destination "$release\probe$bits.exe"
    }
    $root=(Resolve-Path -LiteralPath dist).Path
    @((Get-Item -LiteralPath 'dist\Araglyph-Setup.exe'), (Get-Item -LiteralPath 'dist\Araglyph-Setup-0.4.2.exe'), (Get-Item -LiteralPath 'dist\LICENSE'), (Get-Item -LiteralPath 'dist\THIRD_PARTY_LICENSES.md')) + @(Get-ChildItem -LiteralPath $release.FullName -File) + @(Get-ChildItem -LiteralPath $dataOut.FullName -File) |
        Sort-Object FullName | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.FullName.Substring($root.Length+1).Replace('\','/'))" } |
        Set-Content -LiteralPath dist\SHA256SUMS -Encoding ascii
} finally {
    Pop-Location
}
