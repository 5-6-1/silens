#Requires -Version 5.1
<#
.SYNOPSIS
    Build and run just-open in debug mode, forwarding any arguments.

.DESCRIPTION
    Shorthand for `cargo run -- <arguments>` from the repository root.

.EXAMPLE
    .\scripts\run.ps1

.EXAMPLE
    .\scripts\run.ps1 C:\notes\todo.md
#>
[CmdletBinding()]
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$Arguments
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

try {
    $cargoArgs = @('run')
    if ($Arguments -and $Arguments.Count -gt 0) {
        $cargoArgs += '--'
        $cargoArgs += $Arguments
    }

    & cargo @cargoArgs
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
