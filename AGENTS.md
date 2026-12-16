# Local agent operating guide

This checkout is Jon's local Underlay fork. Work from
`/Users/jon/Downloads/Underlay`. Never work in, symlink back into, or sync
this checkout through iCloud Documents (that path is retired).

## Remote and branch model

- `upstream` = `https://github.com/seg6/underlay.git` (canonical project).
- `origin` = `https://github.com/jmstacey/underlay.git` (Jon's fork; push PR
  branches here).
- `fork` = `https://github.com/ratchethq/underlay.git` (unrelated fork; leave
  untouched).

Branches:

- `main` is a read-only mirror of `upstream/main`. Never commit on `main`,
  never merge features into `main`, and never push local `main` over a remote.
  Sync only with `git switch main && git fetch upstream --prune && git pull
  --ff-only`.
- `personal` is the runnable integration branch. It carries only local
  customizations not yet upstream, plus the local toolchain build fix. This is
  the branch to build and deploy day to day.
- `feat/*` and `fix/*` are one-topic-per-branch, linear, PR-ready branches
  based on fresh `main`. Keep them small, rebase them on `main` after upstream
  updates, and never put merge commits from `personal` into them.

Archived old work lives in `archive/*` tags; keep those tags for recovery.

## Keeping in sync without rework

1. `git fetch upstream --prune`
2. Fast-forward `main` to `upstream/main`.
3. Rebase each active PR branch onto `main`:
   `git switch <branch> && git rebase main`
4. Rebuild `personal` from `main` + the still-unmerged topic branches, then
   keep the local Swift type-checker workaround commit (or drop it once
   upstream builds cleanly with this toolchain). Prefer upstream solutions when
   a local branch overlaps new upstream code; retire superseded local branches.
5. Before implementing anything, check upstream commits/files for overlap.
   Favor upstream solutions and port only the missing delta.

Ownership rule for customizations:

- Keep: screen previews off switch, 12 GiB default disk, dialogs above guest
  screens, and the *Behave like the Mac* pointer/trackpad/natural-scrolling
  preferences.
- Local USB passthrough and guest-memory reclaim were dropped because upstream
  implements them. Do not revive the old local implementations.

## PR workflow

- Branch from fresh `main`, implement one topic, run relevant checks, rebase on
  `main`, then push to `origin` (`jmstacey/underlay`) and open a PR against
  `seg6/underlay:main` when ready.
- Do not force-push shared remote branches without confirming with Jon.
- Do not include this local `AGENTS.md` or the local Swift type-checker fix in
  upstream PR branches unless Jon asks.

## Local customizations and preferences

Preserve these existing defaults keys and behaviors:

- `previews` (default on): when off, no screen pictures are taken or saved,
  existing `preview.png` files are removed, and the library shows the distro
  mark with a note that previews are off.
- `diskGiB` default 12 GiB; settings minimum 12 GiB; stepper step 4 GiB.
- Dialog layering: app alerts and macOS prompts sit above guest screens; guest
  screens hide for prompts from macOS and stay hidden until Linux is requested
  again; input is suspended while a dialog is up.
- `macStylePointers` (*Behave like the Mac*), `naturalTrackpad`,
  `naturalMouse`: mac-style accelerated input uses
  `Underlay Mouse Follows the Mac` and `Underlay Trackpad Follows the Mac`;
  raw Linux input uses `Underlay Trackpad`/`Underlay Mouse`.

## Build and deploy

```sh
cd /Users/jon/Downloads/Underlay
vendor/build.sh          # only when vendor sources/patches change
dist/dev-build.sh        # builds underlayd, CLI and host Swift app
```

For a full bundle, the verified local guest assets are under `target/guest/`
(`Image`, `builder.img`, `unlock.img`, `pkgs/`). The local guest agent was
cross-compiled for aarch64 Linux and the packages/initramfs were assembled
locally because this Mac has no Docker/Arch build environment. Keep those
generated assets in `target/`; they are ignored by git. Then run:

```sh
mkdir -p target/shaders
zstd -dc dist/shaders.tar.zst | tar -x -C target/shaders --strip-components 1
dist/bundle.sh -k target/guest/Image -b target/guest/builder.img \
  -u target/guest/unlock.img -p target/guest/pkgs -s target/shaders
```

Deploy only after the bundle verifies:

```sh
rm -rf /Applications/Underlay.app
ditto target/Underlay.app /Applications/Underlay.app
```

The pre-change working app archive is:

`/Users/jon/Backups/Underlay/Underlay-20261215-221855.app.zip`

Restore it with `ditto -x -k <zip> /tmp/restore` and copy `Underlay.app` to
`/Applications/Underlay.app` if a rollback is needed. Keep `/Applications`
and user Application Support data untouched unless Jon asks for a rollback.

Known local toolchain caveat: the installed Command Line Tools Swift 6.4 can
time out type-checking upstream's `Library.swift` sidebar expression; the
`personal` branch includes a local refactor of `MachineRows` for that. `swift
test` also cannot resolve XCTest on this CLT-only setup; `dist/dev-build.sh`
and app UI snapshot smoke tests are the practical checks. No OS credentials or
user data should be deleted, and no remote-branch rewrites are allowed.
