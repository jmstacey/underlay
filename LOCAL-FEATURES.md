# Local features on `personal`

Upstream reviewed: `seg6/underlay` `main` at `8d394bf` (0.4.0). Integration baseline: `personal` at `e3ffe7c`, preserved as `archive/personal-before-upstream-0.4.0`. This ledger lives on `personal` only; carry it forward when rebuilding that branch. Update the upstream revision and the **Applied** column after each review and integration. A merged PR is evidence, not a decision: check the behavior at the upstream revision being adopted.

| Local topic / PR | Behavior in upstream 0.4.0 | Decision for next `personal` | Applied to `personal`? |
| --- | --- | --- | --- |
| `fix/usb-endpoint-stalls` ([#34][34], closed) | `99b953e` maps both stall codes to `EPIPE`; verified against upstream's USB code with a regression check. | Retire: covered. | No; local topic archived. |
| `fix/no-access-gate` ([#25][25], merged) | `7182c2e` and `d3d3824` allow creating, importing, and duplicating machines before granting macOS access. | Retire: covered. | No; local topic archived. |
| `feat/cross-display-pointer-placement` ([#29][29], closed) | `73440ff`, `298da75`, and `9702cf6` carry pointer handoff, scaled motion, and windowed input; 0.4.0 retains the handoff. | Retire: covered. | No; local topic archived. |
| `feat/previews-toggle` ([#27][27], merged) | The toggle was merged, then removed in `95fdc3e`. Live refreshes stay in memory, but leaving full-screen Linux for the library and powering off can write `preview.png`, even if the old preference was off. | Keep: off means no capture, no saved previews, and cleanup of existing files. | Old patch present; not ported to 0.4.0. |
| `fix/default-disk-12gib` ([#24][24], closed) | Normal setup creates a sparse 128 GiB disk with no size picker. Resources can reduce a requested size only to the greater of 16 GiB or the existing disk capacity; it cannot shrink a provisioned 128 GiB disk. Capacity changes use 4 GiB steps. | Keep: 12 GiB default and floor for new disks, with 4 GiB steps. Reuse upstream's existing-capacity check so larger disks are not shrunk. | Old patch present; not ported to 0.4.0. |
| `fix/dialogs-over-guest` ([#26][26], merged) | `ffa2099` keeps Linux visible behind Touch ID and disk-unlock prompts and pauses guest input until they close. | Pending a hands-on test of unmodified upstream. Keep the old patch available in the meantime. | Old patch present; not ported to 0.4.0. |
| `feat/behave-like-mac` ([#28][28], closed) | Trackpad recovery and scroll routing fixes landed; `95fdc3e` removed Mac-style input preferences in favor of Linux acceleration and scrolling. | Keep `feat/behave-like-mac` and its full behavior on `personal`: Mac acceleration, scroll direction and scale, separate devices, and handoff recovery without a jump on first guest motion. | Original patch still on `personal`; user confirmed the handoff fix on `test/0.4.0-upstream-dialogs`. |
| `feat/usb-drive-handoff` ([#34][34], closed) | `af5b900` covers menu discovery and return to the Mac. Attaching copies a Terminal command for `sudo`; the direct administrator-prompt flow did not land. | Keep direct menu attachment with macOS administrator approval. Reuse upstream discovery, return, and USB transport wherever they preserve local functionality. | Old patch present; not ported to 0.4.0. |
| `feat/cursor-debug` (local only) | No dual-cursor diagnostic overlay upstream. | Keep. | Old patch present; not ported to 0.4.0. |
| Swift build workaround (integration only) | `dist/dev-build.sh` builds unmodified 0.4.0 with the local Swift toolchain. | Drop the standalone workaround when rebuilding. | No; current `personal` is still on the pre-0.4.0 base. |

The three retired topic tips are recoverable under `archive/upstream-0.4.0/<topic>` in Downloads. Retiring a branch name did not remove its changes from the old `personal` build. No 0.4.0 `personal` rebuild or deployment has happened.

## 0.4.0 dialog-test build

`test/0.4.0-upstream-dialogs` at `872ecfa77764368d1a8627e960a51d24ac22949f` contains previews off, 12 GiB disks, Mac-style input with upstream pointer handoff/recovery, direct USB menu attachment, and the dual-cursor overlay. It excludes the local dialog patch and the old Swift workaround. The commits are on the test branch only, not applied to `personal`.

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

[24]: https://github.com/seg6/underlay/pull/24
[25]: https://github.com/seg6/underlay/pull/25
[26]: https://github.com/seg6/underlay/pull/26
[27]: https://github.com/seg6/underlay/pull/27
[28]: https://github.com/seg6/underlay/pull/28
[29]: https://github.com/seg6/underlay/pull/29
[34]: https://github.com/seg6/underlay/pull/34
