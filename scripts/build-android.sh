#!/usr/bin/env bash
# Builds the Android APK: crates/app as libapp.so (cargo-ndk), then the Gradle project in android/.
# Needs the Android SDK and NDK (ANDROID_HOME, ANDROID_NDK_HOME), Java 17 and Gradle 8.9 or later.
# The argument is the Gradle task: assembleDebug (default; debug-signed, installs with adb) or
# assembleRelease (unsigned; sign it before installing or uploading).
set -euo pipefail
cd "$(dirname "$0")/.."
TASK="${1:-assembleDebug}"

if ! command -v cargo-ndk &> /dev/null; then
    echo "[*] Installing cargo-ndk..."
    cargo install cargo-ndk --locked
fi

echo "[*] Building crates/app for Android (arm64-v8a, armeabi-v7a, x86_64)..."
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o android/app/src/main/jniLibs build --package app --release

version=$(grep -m 1 -E '^version = "' Cargo.toml | cut -d '"' -f 2)
echo "[*] Packaging the APK with Gradle ($TASK, version $version)..."
gradle -p android "$TASK" -PappVersion="$version"
echo "[+] Android build complete: android/app/build/outputs/apk/"
