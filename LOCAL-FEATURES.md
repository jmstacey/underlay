# Local features on `personal`

Upstream reviewed: `seg6/underlay` `main` at `90ab706a1745c965b14ae6d34f76484a02ab0418` (v0.4.3) with the final `feat/libkrun-2` port at `46b9d7f` merged into `personal` at `df76f39`. The active local features below are retained on the new base; the earlier v0.4.1 ledger entries remain for their provenance. `dist/dev-build.sh` paths and the local test build use the current upstream layout.

| Local topic / PR | Behavior in upstream 0.4.1 | Decision | In rebuilt `personal` |
| --- | --- | --- | --- |
| `fix/usb-endpoint-stalls` ([#34][34], closed) | `99b953e` maps both stall codes to `EPIPE`. | Retired; covered. | Upstream only. |
| `fix/no-access-gate` ([#25][25], merged) | `7182c2e` and `d3d3824` allow creating, importing, and duplicating machines before granting macOS access. | Retired; covered. | Upstream only. |
| `feat/cross-display-pointer-placement` ([#29][29], closed) | `73440ff`, `298da75`, and `9702cf6` carry pointer handoff, scaled motion, and windowed input. | Retired; use upstream handoff as the base for Mac-style input. | Upstream plus the Mac-mode parking fix below. |
| `feat/previews-toggle` ([#27][27], merged) | The toggle was merged, then removed in `95fdc3e`. Live refreshes stay in memory, but the app can still save `preview.png` when leaving full-screen Linux or powering off. | Keep: off means no capture, no saved previews, and cleanup of existing files. | `dd358c9`. |
| `fix/default-disk-12gib` ([#24][24], closed) | The new Hardware picker lets users choose capacity before creation, but starts at 128 GiB and cannot go below it. The existing-disk floor prevents shrinking. | Keep: 12 GiB default and floor, with 4 GiB steps in setup and Configure. Never shrink existing disks. | `26a39b7`, `32ad9f6`. |
| `fix/dialogs-over-guest` ([#26][26], merged) | `ffa2099` leaves Linux visible behind Touch ID and disk-unlock prompts while suspending guest input. Jon confirmed the upstream behavior works. | Retired; covered. | Upstream only; see retirement record below. |
| `feat/behave-like-mac` ([#28][28], closed) | Trackpad recovery and scroll routing fixes landed; `95fdc3e` removed the Mac-style preferences. | Keep: acceleration, scroll direction and scale, separate devices, and handoff without a jump on first guest motion. Jon confirmed the 0.4.0 retest fix. | `8e0bc96`, `c6d1c8b`. Published as a standalone [0.4.1 port](https://github.com/jmstacey/underlay/tree/feat/behave-like-mac-0.4.1) at `6a347bc`; the original PR branch is unchanged. |
| `feat/usb-drive-handoff` ([#34][34], closed) | `af5b900` covers menu discovery and return to the Mac. Attaching copies a Terminal command for `sudo`. | Keep direct menu attachment with macOS administrator approval, using upstream discovery, return, and USB transport. | `571490e`, `2d87a0b` (also adds the app-menu entry). |
| `feat/cursor-debug` (local only) | No dual-cursor diagnostic overlay upstream. | Keep. | `7517114`. |
| Swift build workaround (integration only) | Upstream builds with full Xcode selected. | Drop the standalone workaround. | Not carried forward. |

## Refreshing active branches on the final libkrun 2 port

The active topic branches still point at their original pre-port bases. `personal` carries the tested 0.4.3 versions integrated with `feat/libkrun-2`; refresh a standalone branch from `46b9d7f` and replay only its feature delta (preferring the integrated commits below over rebasing the old topic directly).

| Active branch | Current base | Work needed on final libkrun 2 |
| --- | --- | --- |
| `feat/previews-toggle` (`4bcd6fb`) | `257d932` (0.3.1) | Host-only. Replaying the old tip conflicts in `AppPreferences.swift` and `Interface.swift`; port `dd358c9` plus the preview tests instead. No libkrun changes. |
| `fix/default-disk-12gib` (`fba5773`) | `257d932` | Host-only. Replaying conflicts in `Machines.swift`, `Settings.swift` and `MachineSettingsTests.swift` after the Hardware picker redesign; port `26a39b7` and `32ad9f6`. No libkrun changes. |
| `feat/behave-like-mac` (`57a2832`) | `257d932` | Superseded pre-0.4.0 line; do not rebase. Use the 0.4.1 port below. |
| `feat/behave-like-mac-0.4.1` (`6a347bc`) | `fa7a41f` (0.4.1) | Replay conflicts in `AppPreferences.swift` and `Interface.swift`; `input.rs` merges, but preserve the final `CString`/`BytesMut` input callbacks and add the Mac names and `MouseMac` device as in the personal merge. Rebuild the Mac guest agent/kit. No libkrun patch or FFI change. |
| `feat/usb-drive-handoff` (`34acbb9`) | `257d932` | Drop `abc8513`, which is already upstream as `99b953e`. Replaying conflicts in `README.md`, `docs/peripherals.md`, `Interface.swift`, `USBAttachments.swift`, `USBSection.swift` and `USBAttachmentTests.swift`; port the menu attachment from `571490e` and `2d87a0b` over upstream discovery/return. No libkrun changes. |
| `feat/cursor-debug` (`4dc89d0`) | `257d932` | Host-only; applies cleanly to the final base. Rebase the two commits. No libkrun changes. |

All active features are host, guest-agent or protocol changes; none needs a new libkrun, Mesa, virglrenderer or kernel patch. The 12-patch libkrun 2 series and the pinned renderer/kernel packages remain unchanged.

The 0.4.1 dev build, 179 Swift tests, 56 Rust tests, Linux ARM64 guest-agent build, four UI snapshots, and production-identity bundle verification passed. The staged bundle is `~/Downloads/Underlay/target/upstream-0.4.1-checks/Underlay.app`. The installed 0.4.0 app and VM library were not changed. No live VM was booted as part of this update.

## 0.4.0 dialog-test build

`test/0.4.0-upstream-dialogs` at `872ecfa77764368d1a8627e960a51d24ac22949f` contains previews off, 12 GiB disks, Mac-style input with upstream pointer handoff/recovery, direct USB menu attachment, and the dual-cursor overlay. It excludes the local dialog patch and the old Swift workaround. The updated ports are on the 0.4.1 integration listed above.

The bundle is `~/Downloads/Underlay/target/dialog-test/underlay-dev.app`. It uses the development bundle ID and its own library at `~/Library/Application Support/underlay-dev`; the temporary override pointing at the normal library has been removed. Use a disposable VM or a copy of a shut-down VM. The current bundle is ad hoc; a persistent code-signing identity is needed for normal `dist/bundle.sh -d` rebuilds that retain macOS permissions. The host build, 173 Swift tests, 56 Rust tests, three library snapshots, and bundle verification (including the rebuilt Linux agent in the guest kit and both initramfs images) passed. No live guest boot, Touch ID, disk unlock, or physical USB handoff was tested by the build checks. For a dialog test, check what stays visible, whether Linux receives input during the prompt, and where focus goes after dismissal.

The standard-identity retest bundle is `~/Downloads/Underlay/target/production-retest/Underlay.app` at `c9b1c17` (0.4.0 base, no library override). It keeps the normal VM library, preferences, and disk-key service and still excludes the local dialog patch. The first build at `target/production-test/Underlay.app` was not overwritten. The retest bundle is installed and verified at `/Applications/Underlay.app`. The previous 0.3.1 app is backed up at `~/Downloads/Underlay-App-Backups/Underlay-0.3.1-before-0.4.0-20261226-204459.app.backup`. No VM was started or modified during installation.

- `27685e7` restores the original Mac-mode cursor parking and precise scroll scale while retaining upstream's stale-motion guard and cross-display layout. A direct merge of the old topic conflicts with upstream's removal of Mac input; the tested port has no unresolved conflicts. The original topic tip `57a2832` is unchanged.
- `c9b1c17` renders the status icon as a bitmap template and adds **Underlay → USB Devices** in the app menu as an alternate entry to the same menu. The original test process exposed a status item via macOS Accessibility, but its icon was not visible in the inspected region.
- All 176 Swift tests and bundle verification passed. Jon confirmed Mac-style pointer handoff works again. He also confirmed the status icon appears with Dimble quit; Dimble reports the staged Underlay is incompatible because it runs outside `/Applications`. USB attachment is still pending a live test.

## Retirement record: upstream v0.4.0

Verified in [`seg6/underlay` v0.4.0](https://github.com/seg6/underlay/tree/v0.4.0), release commit `8d394bfda9acd212436e1e62b4829c01115293db`. The canonical Git commits below record the changes themselves, regardless of the GitHub PR's merge status.

| Archived topic | Canonical upstream commits |
| --- | --- |
| `fix/usb-endpoint-stalls` | [`99b953e`](https://github.com/seg6/underlay/commit/99b953edff8a82fd6ebc32ca2454168ed351a9f5): map both IOUSBHost stall codes to `EPIPE`. |
| `fix/no-access-gate` | [`7182c2e`](https://github.com/seg6/underlay/commit/7182c2ecb80dfc3130fb407b9eb554158f11e42a) and [`d3d3824`](https://github.com/seg6/underlay/commit/d3d3824f49de3ba8907fdcc8e06f55474d55d8c8): allow creation without access grants, remove the retired gate, and test shortcut practice without permissions. [`f52f463`](https://github.com/seg6/underlay/commit/f52f463857c8d2497f2aa241d161cc6934fba826) limits remaining warnings to missing shortcut access. |
| `feat/cross-display-pointer-placement` | [`ab60dc6` through `c80ac5b`](https://github.com/seg6/underlay/compare/99b953edff8a82fd6ebc32ca2454168ed351a9f5...c80ac5bb6764f625e07e353d091a52bc96209d68): place and reassert the pointer across displays (`ab60dc6`, `8d1f01f`, `a12522d`, `2481652`); complete handoff, scale motion, and carry the cursor protocol (`73440ff`, `298da75`, `05dfab4`); handle windowed input and Hyprland reconnects (`9702cf6`, `c80ac5b`). [`03d27c8`](https://github.com/seg6/underlay/commit/03d27c84b1b5e5f6891fd08f6c6b7e4926b31119) adds guest-side routing and HiDPI checks. |

## Retirement record: dialogs over Linux (archived on v0.4.1)

Local tip `37a8f2d186acc8b1ae5e215d77c494970a39b22b` is preserved as `archive/upstream-0.4.1/fix/dialogs-over-guest`. The upstream changes shipped in [v0.4.0](https://github.com/seg6/underlay/tree/v0.4.0) and are retained in [v0.4.1](https://github.com/seg6/underlay/tree/v0.4.1) (`fa7a41fa4f3c38744b70f7745dfd812e1f4ee843`). Jon accepted the upstream behavior after hands-on testing; `personal` no longer hides Linux behind system prompts.

- [`a21ed5d`](https://github.com/seg6/underlay/commit/a21ed5df443f0b32da585ab2b0783dd0988f72f7) and [`7baa076`](https://github.com/seg6/underlay/commit/7baa0766b72e20dbc481aa6f67f39064c2a422e6): land [#26][26], correct app dialog ordering, and centralize prompt handling.
- [`8c2e1c8`](https://github.com/seg6/underlay/commit/8c2e1c82e9081f1ea62a33ce80c4aefedf66b491) and [`ffa2099`](https://github.com/seg6/underlay/commit/ffa2099743b412ba960aa8c2d4a7b0f825f683e8): fix full-screen disk-unlock layering, then keep Linux visible beneath disk unlock and Touch ID while pausing guest input.

[24]: https://github.com/seg6/underlay/pull/24
[25]: https://github.com/seg6/underlay/pull/25
[26]: https://github.com/seg6/underlay/pull/26
[27]: https://github.com/seg6/underlay/pull/27
[28]: https://github.com/seg6/underlay/pull/28
[29]: https://github.com/seg6/underlay/pull/29
[34]: https://github.com/seg6/underlay/pull/34
