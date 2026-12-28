#!/bin/bash
# Exercise Core Audio state handling without querying permissions or opening
# hardware. Use the existing vendor object database, never its working tree.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
source_tree=${1:-$root/target/vendor/src/libkrun}
rev=$(sed -n 's/^LIBKRUN_REV=\([0-9a-f]*\).*/\1/p' "$root/vendor/build.sh")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
git -C "$source_tree" archive "$rev" | tar -xf -
for patch in "$root"/patches/libkrun/*.patch; do
    git apply "$patch"
done
cargo test --locked -p krun-devices --lib --features snd coreaudio::tests
cargo test --locked -p krun-utils --lib macos::epoll::tests::empty_wait_honors_timeout
