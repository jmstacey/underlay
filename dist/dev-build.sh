#!/bin/sh
# Build the host locally, or one component at a time for the release cache.
set -eu
cd "$(dirname "$0")/.."
# For the oldest macOS the app runs on, as vendor/build.sh builds.
export MACOSX_DEPLOYMENT_TARGET=27.0
sdk=$(find /Library/Developer/CommandLineTools/SDKs -maxdepth 1 -name "MacOSX27*.sdk" 2>/dev/null | sort -V | tail -1)
[ -z "$sdk" ] || export SDKROOT="$sdk"

rust() {
    cargo build --locked --release -p underlayd -p underlay-cli
    # Every link drops the hypervisor entitlement.
    codesign -s - --entitlements dist/underlayd.entitlements -f target/release/underlayd
}

# Swift Build forces whole-module compilation in release mode. Prefer
# optimized per-file compilation while SwiftPM offers the native driver.
incremental_swift() {
    if swift build --help-hidden | grep -q '^[[:space:]]*native[[:space:]]'; then
        set -- "$@" --build-system native -Xswiftc -no-whole-module-optimization -Xswiftc -incremental
    fi
    swift "$@" -c release --package-path host
}

case ${1:-dev} in
    dev)
        export CARGO_INCREMENTAL=1
        rust
        incremental_swift build
        ;;
    rust) CARGO_INCREMENTAL=1 rust ;;
    swift) incremental_swift build ;;
    test) incremental_swift test --scratch-path target/host-tests ;;
    release) rust; swift build -c release --package-path host ;;
    *) echo "usage: $0 [dev|release|rust|swift|test]" >&2; exit 2 ;;
esac
