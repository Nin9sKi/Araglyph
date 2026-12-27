# Build-time utility only. No download runs inside the keyboard or Settings.
param([switch]$Fetch)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
Push-Location (Split-Path $PSScriptRoot)
try {
    $dir=New-Item -ItemType Directory -Force -Path target\language-pack
    function Get-VerifiedPackFile([string]$Url, [string]$Path, [string]$Digest) {
        if (!(Test-Path -LiteralPath $Path)) {
            if (!$Fetch) {throw "Missing $Path. Use -Fetch to download the pack inputs."}
            Invoke-WebRequest -Uri $Url -OutFile $Path
        }
        if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Digest) {
            throw "Invalid SHA-256 for $Path"
        }
    }
    Get-VerifiedPackFile 'https://github.com/ggml-org/llama.cpp/releases/download/b9000/llama-b9000-bin-win-cpu-x64.zip' 'target\runtime-b9000.zip' '8294e287933d3212aa93a32e1ceb800722bede14d9692d405679d4ba77cf05db'
    Get-VerifiedPackFile 'https://huggingface.co/Qwen/Qwen3-4B-GGUF/resolve/bc640142c66e1fdd12af0bd68f40445458f3869b/Qwen3-4B-Q4_K_M.gguf' 'target\language-pack\Qwen3-4B-Q4_K_M.gguf' '7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5'
    Get-VerifiedPackFile 'https://raw.githubusercontent.com/ggml-org/llama.cpp/b9000/LICENSE' 'target\language-pack\llama-LICENSE.txt' '94F29BBED6A22C35B992C5C6EBF0E7C92F13B836B90F36F461C9CF2F0F1D010D'
    Get-VerifiedPackFile 'https://raw.githubusercontent.com/llvm/llvm-project/main/openmp/LICENSE.TXT' 'target\language-pack\llvm-LICENSE.txt' 'FDAD1758A9E1F9D5A81E18879B3406772115EDC92C24BFA36B70C654F325E8E4'
    Get-VerifiedPackFile 'https://huggingface.co/Qwen/Qwen3-4B/raw/main/LICENSE' 'target\language-pack\qwen-LICENSE.txt' '832DD9E00A68DD83B3C3FB9F5588DAD7DCF337A0DB50F7D9483F310CD292E92E'
    Expand-Archive -LiteralPath target\runtime-b9000.zip -DestinationPath $dir.FullName -Force
    & "$env:USERPROFILE\AppData\Local\Programs\Inno Setup 6\ISCC.exe" /Q installer\language-pack.iss
    if ($LASTEXITCODE) {throw 'Language pack compilation failed'}
    $out='target\packages\LanguagePack'
    Get-ChildItem -LiteralPath $out -Filter 'Araglyph-Language-Pack*' -File |
        Sort-Object Name | ForEach-Object { "$((Get-FileHash -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.Name)" } |
        Set-Content -LiteralPath (Join-Path $out 'SHA256SUMS') -Encoding ascii
} finally {
    Pop-Location
}
