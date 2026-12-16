[CmdletBinding()]
param(
    [ValidateSet('LLVM', 'MSVC')]
    [string]$Toolchain = 'LLVM',
    [switch]$Offline
)

$ErrorActionPreference = 'Stop'
$project = $PSScriptRoot
$target = Join-Path $project 'target/package'
$dist = Join-Path $project 'dist'
$cargoArgs = @('build', '--locked', '--release', '--target-dir', $target)
if ($Offline) { $cargoArgs += '--offline' }

$savedLinker = $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER
$savedFlags = $env:RUSTFLAGS
Push-Location -LiteralPath $project
try {
    if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
        throw 'Install Rust from https://rustup.rs/, then reopen PowerShell.'
    }

    if ($Toolchain -eq 'LLVM') {
        $hostToolchain = 'stable-x86_64-pc-windows-gnullvm'
        $installed = rustup toolchain list
        if ($LASTEXITCODE) { throw 'Rustup could not list installed toolchains.' }
        if (-not ($installed -match "^$hostToolchain(?:\s|$)")) {
            if ($Offline) { throw "The $hostToolchain toolchain is required in offline mode." }
            rustup toolchain install $hostToolchain --profile minimal
            if ($LASTEXITCODE) { throw 'Rustup could not install the build toolchain.' }
        }
        $sysroot = rustup run $hostToolchain rustc --print sysroot
        if ($LASTEXITCODE) { throw 'Rust could not locate its toolchain directory.' }
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = Join-Path $sysroot 'lib/rustlib/x86_64-pc-windows-gnullvm/bin/rust-lld.exe'
        $env:RUSTFLAGS = '-C linker-flavor=ld.lld -C link-self-contained=yes'
        cargo "+$hostToolchain" @cargoArgs
    } else {
        cargo +stable-x86_64-pc-windows-msvc @cargoArgs
    }
    if ($LASTEXITCODE) { throw "The release build failed with exit code $LASTEXITCODE." }

    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $exe = Join-Path $dist 'Screenward.exe'
    $readme = Join-Path $dist 'Start here.txt'
    $archive = Join-Path $dist 'Screenward-windows-x64.zip'
    Copy-Item -LiteralPath (Join-Path $target 'release/screenward.exe') -Destination $exe -Force
    @'
Screenward for Windows 11 (x64)

Extract the ZIP and double-click Screenward.exe. Screenward runs in the tray.
Look under the taskbar overflow arrow if the tray icon is hidden.

New app windows follow your last work monitor by default.
Use the tray menu to follow the cursor instead, pause placement, or exit.
Native Alt+Tab follows the cursor on Windows builds Screenward recognizes.

To update an older copy, exit it from the tray before opening the new EXE.
'@ | Set-Content -LiteralPath $readme -Encoding UTF8
    Compress-Archive -LiteralPath $exe, $readme -DestinationPath $archive -Force
    Write-Host "Executable $exe"
    Write-Host "Portable ZIP $archive"
} finally {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = $savedLinker
    $env:RUSTFLAGS = $savedFlags
    Pop-Location
}
