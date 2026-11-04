#Requires -Version 5.1
<#
.SYNOPSIS
    Build the optimized binary and report its size.

.DESCRIPTION
    The design targets a binary under 30 MB (see 本项目.md, section 6). This
    script builds with the release profile, prints the size against that budget
    and, with -Stage, copies the executable to dist/.

.PARAMETER Stage
    Copy the built executable to dist/.

.PARAMETER EnforceBudget
    Exit 1 when the binary exceeds the 30 MB budget.

.EXAMPLE
    .\scripts\release.ps1

.EXAMPLE
    .\scripts\release.ps1 -Stage -EnforceBudget
#>
[CmdletBinding()]
param(
    [switch]$Stage,
    [switch]$EnforceBudget
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$budgetMb = 30

Push-Location $root

try {
    Write-Host '==> cargo build --release' -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $exe = Join-Path $root 'target\release\just-open.exe'
    if (-not (Test-Path $exe)) {
        throw "release binary not found: $exe"
    }

    $sizeMb = (Get-Item $exe).Length / 1MB
    $verdict = if ($sizeMb -le $budgetMb) { 'within budget' } else { 'OVER budget' }

    Write-Host ''
    Write-Host ('Binary : ' + $exe)
    Write-Host ('Size   : {0:N2} MB ({1}, budget {2} MB)' -f $sizeMb, $verdict, $budgetMb)

    if ($Stage) {
        $dist = Join-Path $root 'dist'
        New-Item -ItemType Directory -Force -Path $dist | Out-Null
        $staged = Join-Path $dist 'just-open.exe'
        Copy-Item -Force $exe $staged
        Write-Host ('Staged : ' + $staged)
    }

    if ($EnforceBudget -and $sizeMb -gt $budgetMb) {
        exit 1
    }
}
finally {
    Pop-Location
}
