#!/bin/bash
# Push one version commit. CI tags it only after the DMG has passed verification.
set -euo pipefail
cd "$(dirname "$0")/.."
version=${VERSION:-}
[[ $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || {
    echo 'Usage: make release VERSION=x.y.z' >&2; exit 1;
}
[[ $(git branch --show-current) == main ]] || { echo "Release from main" >&2; exit 1; }
notes=docs/releases/$version.md
[[ -z $(git status --porcelain -- . ":(exclude)$notes") ]] || { echo "Commit unrelated changes first" >&2; exit 1; }
git fetch origin main
[[ $(git rev-parse HEAD) == "$(git rev-parse FETCH_HEAD)" ]] || { echo "Sync main first" >&2; exit 1; }
if git ls-remote --exit-code origin "refs/tags/v$version"; then
    echo "Tag v$version already exists" >&2; exit 1
else
    [[ $? == 2 ]] || exit 1
fi
python3 - "$version" <<'PY'
from pathlib import Path
import re, sys
cargo = Path("Cargo.toml")
text = cargo.read_text()
old = re.search(r'^version = "([^"]+)"$', text, re.M)[1]
new = sys.argv[1]
if tuple(map(int, new.split("."))) <= tuple(map(int, old.split("."))):
    sys.exit(f"Version must be newer than {old}")
cargo.write_text(text.replace(f'version = "{old}"', f'version = "{new}"', 1))
PY
cargo update --workspace --offline
git add Cargo.toml Cargo.lock
if [[ -f $notes ]]; then git add "$notes"; fi
git commit -m "release: $version"
git push origin HEAD:main
