#Requires -Version 5.1
<#
.SYNOPSIS
    Run the project quality gate.

.DESCRIPTION
    Runs cargo fmt --check, cargo clippy (all targets, warnings as errors) and the
    test suite. Every step runs even when an earlier one fails, so a single
    invocation shows the whole picture. Exits 1 when anything failed.

.PARAMETER Fix
    Format the sources instead of checking them.

.PARAMETER SkipTests
    Skip cargo test for a quick format/lint pass.

.EXAMPLE
    .\scripts\check.ps1

.EXAMPLE
    .\scripts\check.ps1 -Fix -SkipTests
#>
[CmdletBinding()]
param(
    [switch]$Fix,
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

$failed = @()

try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'cargo was not found on PATH.'
    }

    if ($Fix) {
        Write-Host '==> cargo fmt' -ForegroundColor Cyan
        cargo fmt
        if ($LASTEXITCODE -ne 0) { $failed += 'cargo fmt' }
    }
    else {
        Write-Host '==> cargo fmt --check' -ForegroundColor Cyan
        cargo fmt --check
        if ($LASTEXITCODE -ne 0) { $failed += 'cargo fmt --check' }
    }

    Write-Host '==> cargo clippy --all-targets --locked -- -D warnings' -ForegroundColor Cyan
    cargo clippy --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { $failed += 'cargo clippy' }

    if (-not $SkipTests) {
        Write-Host '==> cargo test --locked' -ForegroundColor Cyan
        cargo test --locked
        if ($LASTEXITCODE -ne 0) { $failed += 'cargo test' }
    }
}
finally {
    Pop-Location
}

Write-Host ''
if ($failed.Count -gt 0) {
    Write-Host ('FAILED: ' + ($failed -join '; ')) -ForegroundColor Red
    exit 1
}

Write-Host 'All checks passed.' -ForegroundColor Green
