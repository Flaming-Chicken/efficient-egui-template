#!/usr/bin/env bash
# Builds the iOS app: crates/app as a static library, then the Xcode project XcodeGen generates
# from ios/project.yml. Needs macOS with Xcode and XcodeGen (brew install xcodegen).
# Builds for the simulator without signing by default. --device builds for iPhone and needs
# DEVELOPMENT_TEAM set to your Apple team ID.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$(uname -s)" != "Darwin" ]; then
    echo "[!] iOS builds need macOS with Xcode." >&2
    exit 1
fi
if ! command -v xcodegen &> /dev/null; then
    echo "[!] XcodeGen is missing: brew install xcodegen" >&2
    exit 1
fi

if [ "${1:-}" = "--device" ]; then
    target=aarch64-apple-ios; sdk=iphoneos; destination="generic/platform=iOS"
    : "${DEVELOPMENT_TEAM:?Set DEVELOPMENT_TEAM to your Apple team ID for device builds}"
    signing=(DEVELOPMENT_TEAM="$DEVELOPMENT_TEAM" -allowProvisioningUpdates)
else
    target=aarch64-apple-ios-sim; sdk=iphonesimulator; destination="generic/platform=iOS Simulator"
    signing=(CODE_SIGNING_ALLOWED=NO)
fi

rustup target add "$target" > /dev/null
echo "[*] Building crates/app for $target..."
cargo build --package app --lib --release --target "$target"

version=$(grep -m 1 -E '^version = "' Cargo.toml | cut -d '"' -f 2)
echo "[*] Generating ios/App.xcodeproj and building the app (version $version)..."
xcodegen generate --spec ios/project.yml --project ios
xcodebuild -project ios/App.xcodeproj -scheme App -configuration Release -sdk "$sdk" \
    -destination "$destination" -derivedDataPath target/ios/build MARKETING_VERSION="$version" \
    "${signing[@]}" build
echo "[+] iOS build complete: $(find target/ios/build -name App.app -path "*$sdk*" | head -n 1)"
