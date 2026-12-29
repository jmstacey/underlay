"""Choose jobs for the whole push. A manual run builds an ad hoc DMG."""
import os
import re
import subprocess
from pathlib import Path


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def plan(paths, manual, subject, version, previous):
    release = ""
    if not manual and subject.startswith("release: "):
        if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or subject != f"release: {version}" or version == previous:
            raise ValueError("Expected a version bump matching the release subject")
        release = version
    package = manual or bool(release) or any(
        p.startswith((".github/workflows/build.yml", ".github/plan.py", "dist/"))
        and p not in ("dist/dev-build.sh", "dist/underlayd.entitlements")
        for p in paths
    )
    both = package or any(p.startswith(("Cargo.toml", "Cargo.lock", "crates/underlay-proto/")) for p in paths)
    linux = both or any(p.startswith(("guest/", "crates/underlay-agent/")) for p in paths)
    mac = both or any(p.startswith(("host/", ".github/actions/mac/", "vendor/", "patches/",
                                    "crates/underlayd/", "crates/underlay-cli/", "dist/")) for p in paths)
    return dict(linux=linux, mac=mac, package=package, release=release)


def version(manifest):
    return re.search(r'^version = "([^"]+)"$', manifest, re.M)[1]


if __name__ == "__main__":
    manual = os.environ["GITHUB_EVENT_NAME"] == "workflow_dispatch"
    before = os.environ.get("BEFORE")
    paths = []
    previous = ""
    if not manual:
        if before and before.strip("0"):
            if before != git("rev-parse", "HEAD^"):
                subprocess.run(["git", "fetch", "--depth=1", "origin", before], check=True)
            paths = git("diff", "--name-only", "--no-renames", before, "HEAD").splitlines()
            previous = version(git("show", "HEAD^:Cargo.toml"))
        else:
            paths = git("ls-files").splitlines()
    jobs = plan(paths, manual, git("log", "-1", "--format=%s"), version(Path("Cargo.toml").read_text()), previous)
    with open(os.environ["GITHUB_OUTPUT"], "a") as out:
        for key, value in jobs.items():
            print(f"{key}={str(value).lower()}", file=out)
    print(jobs)
