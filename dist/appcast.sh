#!/bin/bash
# Generate a signed appcast for the release DMG using the pinned Sparkle tools.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
: "${SPARKLE_PRIVATE_KEY:?Set SPARKLE_PRIVATE_KEY}"
: "${SPARKLE_PUBLIC_KEY:?Set SPARKLE_PUBLIC_KEY}"
: "${GITHUB_REPOSITORY:?Set GITHUB_REPOSITORY to owner/repository}"
: "${_APP_VERSION:?Set _APP_VERSION to the release version}"
[[ $_APP_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "invalid release version" >&2; exit 1; }
[ -f target/Underlay.dmg ] || { echo "missing target/Underlay.dmg" >&2; exit 1; }

swift -e '
import CryptoKit
import Foundation
let env = ProcessInfo.processInfo.environment
guard let encoded = env["SPARKLE_PRIVATE_KEY"], let bytes = Data(base64Encoded: encoded.trimmingCharacters(in: .whitespacesAndNewlines)),
      bytes.count == 32 || bytes.count == 64,
      let key = try? Curve25519.Signing.PrivateKey(rawRepresentation: bytes.prefix(32)),
      key.publicKey.rawRepresentation.base64EncodedString() == env["SPARKLE_PUBLIC_KEY"] else {
    fputs("Sparkle private key does not match the configured public key\n", stderr)
    exit(1)
}
'
generator=${1:-"$root/host/.build/artifacts/sparkle/Sparkle/bin/generate_appcast"}
[ -x "$generator" ] || { echo "Build the Swift package to get generate_appcast" >&2; exit 1; }
tools=$(mktemp -d "$root/target/appcast.XXXXXX")
mounted=0
cleanup() {
    if [ "$mounted" = 1 ]; then hdiutil detach "$tools/mount"; fi
    rm -rf "$tools"
}
trap cleanup EXIT
mkdir "$tools/mount"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$tools/mount" target/Underlay.dmg
mounted=1
info="$tools/mount/Underlay.app/Contents/Info.plist"
[ "$(plutil -extract CFBundleVersion raw "$info")" = "$_APP_VERSION" ] &&
    [ "$(plutil -extract CFBundleShortVersionString raw "$info")" = "$_APP_VERSION" ] ||
    { echo "DMG version does not match the release" >&2; exit 1; }
[ "$(plutil -extract SUPublicEDKey raw "$info")" = "$SPARKLE_PUBLIC_KEY" ] ||
    { echo "DMG Sparkle public key does not match the configured key" >&2; exit 1; }
feed=$(plutil -extract SUFeedURL raw "$info")
[ "$feed" = "https://github.com/$GITHUB_REPOSITORY/releases/latest/download/appcast.xml" ] ||
    { echo "DMG update feed does not match the release repository" >&2; exit 1; }
hdiutil detach -quiet "$tools/mount"
mounted=0
mkdir "$tools/releases"
ln target/Underlay.dmg "$tools/releases/Underlay.dmg"
printf '%s' "$SPARKLE_PRIVATE_KEY" | "$generator" --ed-key-file - \
    --download-url-prefix "https://github.com/$GITHUB_REPOSITORY/releases/download/v$_APP_VERSION/" \
    --link "https://github.com/$GITHUB_REPOSITORY" \
    --full-release-notes-url "https://github.com/$GITHUB_REPOSITORY/releases/tag/v$_APP_VERSION" \
    -o "$tools/releases/appcast.xml" "$tools/releases/"
mv "$tools/releases/appcast.xml" target/appcast.xml
