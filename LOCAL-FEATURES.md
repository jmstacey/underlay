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
| `feat/behave-like-mac` ([#28][28], closed) | Trackpad recovery and scroll routing fixes landed; `95fdc3e` removed Mac-style input preferences in favor of Linux acceleration and scrolling. | Keep Mac-style acceleration and scrolling controls. Compare handoff recovery against 0.4.0 and carry forward only fixes that improve upstream behavior. | Old patch present; not ported to 0.4.0. |
| `feat/usb-drive-handoff` ([#34][34], closed) | `af5b900` covers menu discovery and return to the Mac. Attaching copies a Terminal command for `sudo`; the direct administrator-prompt flow did not land. | Keep direct menu attachment with macOS administrator approval. Reuse upstream discovery, return, and USB transport wherever they preserve local functionality. | Old patch present; not ported to 0.4.0. |
| `feat/cursor-debug` (local only) | No dual-cursor diagnostic overlay upstream. | Keep. | Old patch present; not ported to 0.4.0. |
| Swift build workaround (integration only) | `dist/dev-build.sh` builds unmodified 0.4.0 with the local Swift toolchain. | Drop the standalone workaround when rebuilding. | No; current `personal` is still on the pre-0.4.0 base. |

The three retired topic tips are recoverable under `archive/upstream-0.4.0/<topic>` in Downloads. Retiring a branch name did not remove its changes from the old `personal` build. No 0.4.0 `personal` rebuild or deployment has happened. Upstream's dev build and isolated library snapshots passed; live VM and USB handoff were not tested.

[24]: https://github.com/seg6/underlay/pull/24
[25]: https://github.com/seg6/underlay/pull/25
[26]: https://github.com/seg6/underlay/pull/26
[27]: https://github.com/seg6/underlay/pull/27
[28]: https://github.com/seg6/underlay/pull/28
[29]: https://github.com/seg6/underlay/pull/29
[34]: https://github.com/seg6/underlay/pull/34
