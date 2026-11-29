#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Builds the iOS app. Needs macOS with Xcode and XcodeGen; runs scripts/build-ios.sh.
.EXAMPLE
    ./scripts/build-ios.ps1 --device
#>
$ErrorActionPreference = "Stop"
if (-not $IsMacOS) {
    Write-Error "iOS builds need macOS with Xcode."
    exit 1
}
bash (Join-Path $PSScriptRoot "build-ios.sh") @args
exit $LASTEXITCODE
