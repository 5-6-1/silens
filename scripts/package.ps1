#Requires -Version 5.1
<#
.SYNOPSIS
    Package the release binary into a distributable zip.

.DESCRIPTION
    Builds (unless -SkipBuild), stages silens.exe together with the docs and
    licences into dist\silens-<version>-windows-x64\, zips that folder, and
    prints the zip size and SHA-256. The version comes from Cargo.toml; bumping
    it is a separate, deliberate edit.

.PARAMETER SkipBuild
    Reuse the existing target\release\silens.exe instead of building.

.EXAMPLE
    .\scripts\package.ps1

.EXAMPLE
    .\scripts\package.ps1 -SkipBuild
#>
[CmdletBinding()]
param(
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$budgetMb = 30

Push-Location $root

try {
    if (-not $SkipBuild) {
        Write-Host '==> cargo build --release' -ForegroundColor Cyan
        cargo build --release
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }

    $exe = Join-Path $root 'target\release\silens.exe'
    if (-not (Test-Path $exe)) {
        throw "release binary not found: $exe (run without -SkipBuild)"
    }

    $version = $null
    foreach ($line in Get-Content (Join-Path $root 'Cargo.toml')) {
        if ($line -match '^version\s*=\s*"([^"]+)"') { $version = $Matches[1]; break }
    }
    if (-not $version) { throw 'could not read version from Cargo.toml' }

    $name = "silens-$version-windows-x64"
    $dist = Join-Path $root 'dist'
    $stage = Join-Path $dist $name
    if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $stage 'docs') | Out-Null

    Copy-Item $exe (Join-Path $stage 'silens.exe')
    foreach ($file in 'README.md', 'README.zh-CN.md', 'LICENSE-GPL', 'LICENSE-MIT', 'LICENSE-APACHE') {
        Copy-Item (Join-Path $root $file) (Join-Path $stage $file)
    }
    # The README is the front door: ship everything it links (screenshots, showcase files,
    # engineering docs and their relative assets), not just two hand-picked documents.
    Copy-Item (Join-Path $root 'docs\*') (Join-Path $stage 'docs') -Recurse -Force

    $zip = Join-Path $dist "$name.zip"
    if (Test-Path $zip) { Remove-Item -Force $zip }
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip

    $sizeMb = (Get-Item $exe).Length / 1MB
    $zipMb = (Get-Item $zip).Length / 1MB
    $hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()

    Write-Host ''
    Write-Host ('Version: ' + $version)
    Write-Host ('Exe    : {0:N2} MB ({1}, budget {2} MB)' -f $sizeMb, $(if ($sizeMb -le $budgetMb) { 'within budget' } else { 'OVER budget' }), $budgetMb)
    Write-Host ('Zip    : {0:N2} MB' -f $zipMb)
    Write-Host ('Path   : ' + $zip)
    Write-Host ('SHA256 : ' + $hash)

    if ($sizeMb -gt $budgetMb) { exit 1 }
}
finally {
    Pop-Location
}
