$ErrorActionPreference = "Stop"

# Prefer LLVM-MinGW UCRT bin if installed via winget so windres/clang/lld match x86_64-pc-windows-gnullvm
$llvmMinGw = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\MartinStorsjo.LLVM-MinGW.UCRT*\*\bin" -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
if ($llvmMinGw) {
    $env:PATH = "$($llvmMinGw.FullName);$env:PATH"
}

Push-Location "$PSScriptRoot\src-tauri"
try {
    cargo +stable-x86_64-pc-windows-gnullvm test
    cargo +stable-x86_64-pc-windows-gnullvm build --release
    Get-Item "target\release\olink.exe" | Select-Object FullName, Length, LastWriteTime
} finally {
    Pop-Location
}
