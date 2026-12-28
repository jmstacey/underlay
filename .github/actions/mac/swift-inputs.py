"""Preserve unchanged SwiftPM input timestamps across fresh CI checkouts."""

import hashlib
import json
import os
import sys
from pathlib import Path

root = Path("host")
state = Path(sys.argv[1]) / "underlay-inputs.json"
previous = json.loads(state.read_text()) if state.exists() else {}
current = {}
for path in [root / "Package.swift", root / "Info.plist",
             *root.glob("Sources/**/*"), *root.glob("Tests/**/*")]:
    if not path.is_file() or path.is_symlink():
        continue
    name = str(path)
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    old = previous.get(name)
    if old and old[0] == digest:
        os.utime(path, ns=(path.stat().st_atime_ns, old[1]))
    current[name] = (digest, path.stat().st_mtime_ns)

state.parent.mkdir(parents=True, exist_ok=True)
state.write_text(json.dumps(current, sort_keys=True))
