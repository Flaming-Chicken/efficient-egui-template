#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Builds the Android APK: crates/app as libapp.so (cargo-ndk), then the Gradle project in android/.
.DESCRIPTION
    Needs the Android SDK and NDK (ANDROID_HOME, ANDROID_NDK_HOME), Java 17 and Gradle 8.9 or later.
.PARAMETER Task
    Gradle task: assembleDebug (default; debug-signed) or assembleRelease (unsigned).
.EXAMPLE
    ./scripts/build-android.ps1 assembleRelease
#>
param(
    [string]$Task = "assembleDebug"
)

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    Write-Host "[*] Installing cargo-ndk..."
    cargo install cargo-ndk --locked
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "[*] Building crates/app for Android (arm64-v8a, armeabi-v7a, x86_64)..."
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o android/app/src/main/jniLibs build --package app --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$version = (Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "[*] Packaging the APK with Gradle ($Task, version $version)..."
gradle -p android $Task "-PappVersion=$version"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "[+] Android build complete: android/app/build/outputs/apk/"
