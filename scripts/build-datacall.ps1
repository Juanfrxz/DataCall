# Run with PowerShell 7 in the x64 native tools environment for Visual Studio.
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $target = if ($env:CARGO_TARGET_DIR) {
        [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR, $root)
    } else { Join-Path $root 'target' }
    $options = @('--locked')
    if ($Offline) { $options += '--offline' }
    if (!$env:CALLING_ONNXRUNTIME_DLL) {
        $oldFlags = $env:RUSTFLAGS
        try {
            $env:RUSTFLAGS = '-C target-feature=-crt-static'
            cargo build @options --manifest-path tools/onnxruntime-dll/Cargo.toml --target-dir "$target/ort" --release
            if ($LASTEXITCODE) { throw 'ONNX Runtime build failed' }
        } finally {
            $env:RUSTFLAGS = $oldFlags
        }
        $env:CALLING_ONNXRUNTIME_DLL = Join-Path $target 'ort/release/onnxruntime.dll'
    }
    if (!(Test-Path -LiteralPath $env:CALLING_ONNXRUNTIME_DLL -PathType Leaf)) {
        throw 'Missing ONNX Runtime DLL'
    }
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_PROFILE_DEV_DEBUG_ASSERTIONS = 'false'
    $env:CARGO_PROFILE_DEV_OVERFLOW_CHECKS = 'true'
    cargo build @options -p app --target-dir $target
    if ($LASTEXITCODE) { throw 'DataCall build failed' }
    $dist = Join-Path $root 'dist/DataCall'
    New-Item -ItemType Directory -Force -Path $dist | Out-Null
    Copy-Item -LiteralPath "$target/debug/teams.exe" -Destination "$dist/DataCall.exe"
    Copy-Item -LiteralPath LICENSE -Destination $dist
    Copy-Item -LiteralPath 'DATACALL-WINDOWS.txt' -Destination $dist
    $hash = (Get-FileHash -LiteralPath "$dist/DataCall.exe" -Algorithm SHA256).Hash
    "$hash  DataCall.exe" | Set-Content -LiteralPath "$dist/SHA256SUMS.txt" -Encoding ascii
    Write-Output "DataCall.exe  SHA256=$hash"
} finally {
    Pop-Location
}
