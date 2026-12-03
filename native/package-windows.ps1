[CmdletBinding()]
param([switch]$Installer)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Push-Location $repo
try {
    $target = Join-Path $repo 'native/target'
    cargo build --release --locked --target-dir $target --manifest-path native/Cargo.toml
    if ($LASTEXITCODE -ne 0) { throw 'Rust release build failed' }
    $stage = Join-Path $target 'portable/SoundPlayer'
    $licenses = Join-Path $stage 'licenses'
    New-Item -ItemType Directory -Force $licenses | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'release/soundplayer-library.exe') -Destination (Join-Path $stage 'SoundPlayer.exe')
    Copy-Item LICENSE $stage
    Copy-Item native/vendor/jszip/LICENSE.markdown (Join-Path $licenses 'JSZip.md')
    Copy-Item native/vendor/material-icons/LICENSE (Join-Path $licenses 'Material-Icons.txt')
    $output = Join-Path $target 'SoundPlayer-Windows-portable.zip'
    Compress-Archive -Path $stage -DestinationPath $output -Force
    Get-FileHash -LiteralPath $output
    if ($Installer) {
        $compiler = Get-Command makensis.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if (!$compiler) { throw 'Install NSIS 3 and add makensis.exe to PATH to build the Windows installer.' }
        & $compiler.Source /V2 native/windows-installer.nsi
        if ($LASTEXITCODE -ne 0) { throw 'Windows installer build failed' }
        Get-FileHash -LiteralPath (Join-Path $target 'SoundPlayer-Rust-Setup.exe')
    }
} finally {
    Pop-Location
}
