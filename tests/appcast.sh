#!/bin/bash
# Exercise release signing with a disposable app, image and key.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
testroot=$(mktemp -d)
trap 'rm -rf "$testroot"' EXIT
mkdir -p "$testroot"/{dist,host,target,app/Underlay.app/Contents/MacOS}
cp "$root/dist/appcast.sh" "$testroot/dist/"
generator="$root/host/.build/artifacts/sparkle/Sparkle/bin/generate_appcast"
cp /usr/bin/true "$testroot/app/Underlay.app/Contents/MacOS/Underlay"
swift -e '
import CryptoKit
import Foundation
let key = Curve25519.Signing.PrivateKey()
try key.rawRepresentation.base64EncodedString().write(toFile: CommandLine.arguments[1], atomically: true, encoding: .utf8)
print(key.publicKey.rawRepresentation.base64EncodedString())
' "$testroot/key" > "$testroot/public"
export SPARKLE_PRIVATE_KEY="$(<"$testroot/key")"
export SPARKLE_PUBLIC_KEY="$(<"$testroot/public")"
export GITHUB_REPOSITORY=example/underlay _APP_VERSION=0.4.5
info="$testroot/app/Underlay.app/Contents/Info.plist"
plutil -create xml1 "$info"
for pair in 'CFBundleIdentifier=io.github.test.underlay' 'CFBundleName=Underlay' 'CFBundleExecutable=Underlay' \
    'CFBundlePackageType=APPL' 'CFBundleVersion=0.4.5' 'CFBundleShortVersionString=0.4.5' \
    "SUPublicEDKey=$SPARKLE_PUBLIC_KEY" 'SUFeedURL=https://github.com/example/underlay/releases/latest/download/appcast.xml'; do
    /usr/libexec/PlistBuddy -c "Add :${pair%%=*} string ${pair#*=}" "$info"
done
codesign -f -s - "$testroot/app/Underlay.app"
hdiutil create -quiet -volname TestUnderlay -srcfolder "$testroot/app" -fs HFS+ -format UDRO "$testroot/target/Underlay.dmg"
bash "$testroot/dist/appcast.sh" "$generator"
test -s "$testroot/target/appcast.xml"
swift -e '
import CryptoKit
import Foundation
final class Enclosure: NSObject, XMLParserDelegate {
    var attributes: [String: String] = [:]
    var version = ""
    private var readingVersion = false
    func parser(_ parser: XMLParser, didStartElement name: String, namespaceURI: String?,
                qualifiedName: String?, attributes: [String: String]) {
        if name == "enclosure" { self.attributes = attributes }
        if name == "sparkle:version" { readingVersion = true }
    }
    func parser(_ parser: XMLParser, foundCharacters string: String) {
        if readingVersion { version += string }
    }
    func parser(_ parser: XMLParser, didEndElement name: String, namespaceURI: String?, qualifiedName: String?) {
        if name == "sparkle:version" { readingVersion = false }
    }
}
let parser = XMLParser(contentsOf: URL(fileURLWithPath: CommandLine.arguments[1]))!
let enclosure = Enclosure()
parser.delegate = enclosure
guard parser.parse(),
      enclosure.version == "0.4.5",
      enclosure.attributes["url"] == "https://github.com/example/underlay/releases/download/v0.4.5/Underlay.dmg",
      let rawKey = Data(base64Encoded: ProcessInfo.processInfo.environment["SPARKLE_PUBLIC_KEY"]!),
      let key = try? Curve25519.Signing.PublicKey(rawRepresentation: rawKey),
      let encodedSignature = enclosure.attributes["sparkle:edSignature"],
      let signature = Data(base64Encoded: encodedSignature),
      let archive = try? Data(contentsOf: URL(fileURLWithPath: CommandLine.arguments[2])),
      enclosure.attributes["length"] == String(archive.count),
      key.isValidSignature(signature, for: archive) else {
    fputs("Invalid appcast enclosure or signature\n", stderr)
    exit(1)
}
' "$testroot/target/appcast.xml" "$testroot/target/Underlay.dmg"
if SPARKLE_PUBLIC_KEY=invalid bash "$testroot/dist/appcast.sh" "$generator"; then
    echo "mismatched signing key was accepted" >&2
    exit 1
fi
if _APP_VERSION=0.4.6 bash "$testroot/dist/appcast.sh" "$generator"; then
    echo "mismatched DMG version was accepted" >&2
    exit 1
fi
if GITHUB_REPOSITORY=example/fork bash "$testroot/dist/appcast.sh" "$generator"; then
    echo "mismatched feed was accepted" >&2
    exit 1
fi
echo "Appcast generation and mismatch checks passed"
