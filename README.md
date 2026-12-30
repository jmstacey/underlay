<p align="center">
  <img src="site/media/icon.png" width="128" alt="">
</p>

<h1 align="center">Underlay</h1>

<p align="center">
  A full Linux desktop on your Apple silicon Mac.
</p>

Run Arch Linux, Fedora, Ubuntu or Debian in a virtual machine. Give Linux
the whole screen and press **⌃⌥⌘H** to switch back to macOS. Your Linux
apps keep running. Press the same shortcut to go back.

> **Personal fork.** This is Jon's custom build of [Underlay](https://github.com/seg6/underlay).
> `main` mirrors upstream; `personal` (the default branch) carries the local work below.
> Build/test details are in [LOCAL-FEATURES.md](LOCAL-FEATURES.md).

Linux uses your Mac’s GPU and gets multitouch input from the trackpad.
You can keep a Mac app on one display and Linux on another, or run Linux
in a window.

## Local branch work

Refreshed on 2026-12-30 against upstream `main` `e6f57de` (v0.5.0 plus
docs/CI). Published topic branches keep their history and merge `main`;
`personal` integrates all five. Unpublished branches may be rebased before
their first push. Once published or under review, branches stay stable:
refresh by merging `main` and pushing fast-forward, with rebases or
force-pushes only when explicitly requested.

| Feature | Branch | What changed |
|---|---|---|
| Previews off | [`feat/previews-toggle`](https://github.com/jmstacey/underlay/tree/feat/previews-toggle) | Turning previews off stops captures, saves nothing, and removes existing `preview.png` files. Upstream merged a toggle, then removed it in `95fdc3e`. |
| 12 GiB default disk | [`fix/default-disk-12gib`](https://github.com/jmstacey/underlay/tree/fix/default-disk-12gib) | New machines start at 12 GiB, with a 12 GiB floor and 4 GiB steps; existing disks are never shrunk. Upstream starts at 128 GiB. |
| Behave like the Mac | [`feat/behave-like-mac-0.4.1`](https://github.com/jmstacey/underlay/tree/feat/behave-like-mac-0.4.1) | macOS pointer acceleration, momentum scrolling, and separate mouse/trackpad scroll direction in full screen. KDE Plasma is the tested target; rebuild the guest agent/kit with the app. The older [`feat/behave-like-mac`](https://github.com/jmstacey/underlay/tree/feat/behave-like-mac) branch is superseded. |
| Direct USB attachment | [`feat/usb-drive-handoff`](https://github.com/jmstacey/underlay/tree/feat/usb-drive-handoff) | Attach a USB device from the USB Devices menu with macOS administrator approval, in both the status menu and the app menu. Upstream discovers and returns devices but still needs a Terminal command to attach. The older [`feat/usb-menu`](https://github.com/jmstacey/underlay/tree/feat/usb-menu) branch is superseded. |
| Dual-cursor debug overlay | [`feat/cursor-debug`](https://github.com/jmstacey/underlay/tree/feat/cursor-debug) | Opt-in overlay that draws both pointers to diagnose drift. Local only. |

### Retired branches

| Topic | Outcome | Archived |
|---|---|---|
| local `feat/libkrun-2` | Retired; upstream 0.5.0's libkrun 2 port (`edc9f49`) superseded the local port. Local tip `46b9d7f` is preserved as tag `archive/feat/libkrun-2-local`; the active branch was removed. | 2026-12-30 |
| [`fix/no-access-gate`](https://github.com/jmstacey/underlay/tree/fix/no-access-gate) | Retired; upstream allows machines to be created and imported before macOS access grants (#25). | 2026-12-19 |
| [`fix/dialogs-over-guest`](https://github.com/jmstacey/underlay/tree/fix/dialogs-over-guest) | Retired; upstream prompt layering keeps Linux visible while pausing guest input (#26). Local fix archived after hands-on testing. | 2026-12-19 |
| [`feat/cross-display-pointer-placement`](https://github.com/jmstacey/underlay/tree/feat/cross-display-pointer-placement) | Retired; upstream pointer handoff, scaling and Hyprland recovery landed (#29 closed). The Mac-mode parking fix is retained in Behave like the Mac. | 2026-12-19 |
| [`fix/usb-endpoint-stalls`](https://github.com/jmstacey/underlay/tree/fix/usb-endpoint-stalls) | Retired; upstream maps IOUSBHost stalls to `EPIPE` (`99b953e`, #34 closed). | 2026-12-17 |

<details>
<summary>Earlier archived snapshots (local <code>archive/*</code> tags)</summary>

| Date | Archived work | Outcome |
|---|---|---|
| 2026-12-13 | `display-packed-rows`, `trackpad-wip`, `pre-rebase` | Display packing experiment dropped; Mac-style trackpad work superseded by Behave like the Mac. |
| 2026-12-15 | `dialog-layering`, `fix/dialogs-over-guest`, `trackpad-mac-style`, `previews-toggle`, `fix/default-disk-12gib` | Early versions; dialog layering replaced by upstream; previews, disk and Mac input reworked into the active branches. |
| 2026-12-15 | `usb-helper`, `usb-devices`, `feat/usb-devices-menu`, `feat/usb-passthrough` | First USB handoff and stall fix; evolved into `feat/usb-drive-handoff`, with the stall fix merged upstream. |
| 2026-12-15 | `feature/reclaim-guest-memory` | Superseded by upstream guest-memory reclaim. |
| 2026-12-15 | `local-main` | Old local `main` snapshot from before `main` became the upstream mirror. |
| 2026-12-16 | `behave-like-mac-combined-before-split`, `personal-before-pointer-split` | Mac input split into one-topic branches; `personal` snapshot before the pointer split. |
| 2026-12-16 – 2026-12-18 | `pr-audit/*` | Saved PR branch tips for review; superseded by upstream merges or refreshed branches. |
| 2026-12-19 | `personal-before-upstream-0.4.0`, `upstream-0.4.0/feat/cross-display-pointer-placement`, `upstream-0.4.0/fix/no-access-gate` | Snapshot before 0.4.0 integration; retired branches preserved. |
| 2026-12-19 | `upstream-0.4.1/fix/dialogs-over-guest` | Retired dialog fix preserved; upstream behavior accepted. |
| 2026-12-26 | `personal-before-upstream-0.4.1` | Snapshot before 0.4.1 integration. |
| 2026-12-30 | `personal-before-upstream-0.5.0`, `feat/libkrun-2-local` | Snapshot before rebuilding `personal` on upstream 0.5.0; local libkrun 2 port archived and retired. |

</details>

## Requirements

You need a Mac with Apple silicon, macOS 26 or later and an internet
connection. The first installation downloads about 1–3 GB, depending on
the desktop you choose.

## Installation

1. Download [Underlay.dmg](https://github.com/seg6/underlay/releases/latest/download/Underlay.dmg),
   open it and drag Underlay to Applications.
2. Open Underlay. If macOS blocks it, go to **System Settings → Privacy &
   Security** and choose **Open Anyway**.
3. Practice switching. Hold **Control, Option and Command**, press **H**,
   then release the keys.
4. Choose a distribution and a desktop. Create your Linux account and
   decide whether to [encrypt the disk](docs/using.md#disk-encryption).
5. Choose **Create Machine**. For an encrypted disk, choose **Set Passphrase**,
   enter your passphrase and choose **Create Encrypted Machine**.
6. Follow the installation in the console. When Linux starts, click
   the preview to open your desktop, login screen or console.

To send shortcuts such as **⌘Tab** to Linux, allow **Accessibility** in
**Underlay → Settings → Permissions**. You can set up Linux without it.
[Microphone](docs/peripherals.md#sound) and [camera access](docs/camera.md) are optional too.

## Usage

Hold **⌃⌥⌘** in Linux to see the main shortcuts. To practice switching
again, open **Settings → Shortcuts → Practice Switching**.

| Shortcut | Action |
|---|---|
| ⌃⌥⌘H | Switch between Linux and macOS |
| ⌃⌥⌘W | Enter or exit full screen on all Linux displays |
| ⌃⌥⌘D | Switch just the display under the pointer in full screen with multiple displays |
| ⌃⌥⌘, | Open Underlay settings |
| ⌃⌥⌘S | Suspend Linux and return to macOS |
| ⌃⌥⌘R | Restart Linux |
| ⌃⌥⌘Q | Power off Linux and return to the library |
| ⌃⌥⌘F | Show or hide frame statistics |

To create another machine, choose **File → New Machine** (⌘N). You can
keep several machines in the library and run one at a time.

## Features

- **Desktops.** Choose GNOME, KDE Plasma or a console on Arch Linux,
  Fedora 45, Ubuntu 26.04 LTS or Debian 13. Arch also offers Hyprland.
  You can [import an ARM64 disk](docs/using.md#import-a-disk) with its existing accounts.
- **Graphics.** Run Wayland at native resolution, including 120 Hz on compatible
  displays. Vulkan uses Venus and KosmicKrisp. OpenGL runs through
  Zink. Video decoding uses the CPU.
- **Input.** Linux handles trackpad gestures, scrolling and mouse
  acceleration. In full screen, **Behave like the Mac** can use macOS
  pointer acceleration and scroll direction instead. You can also use
  media keys and up to four
  [game controllers](docs/peripherals.md#gamepads).
- **Mac integration.** Copy text and images between systems, launch Mac
  apps from Linux and see Linux notifications on your Mac. Use Touch ID
  for screen unlock and administrator requests.
- **Development.** Share a project folder, run `underlay make` in Mac
  Terminal and connect to a Linux server at `localhost`. On supported
  Macs you can enable KVM to run another VM inside Linux.
- **Storage.** Create an encrypted system disk, take snapshots and attach
  up to eight additional raw or qcow2 disks.
- **Devices.** Linux gets sound, battery status, lid events and the Mac’s
  clock. [USB sharing](docs/peripherals.md#usb-device-handoff-experimental)
  is experimental; share a device directly from the USB Devices menu
  with macOS administrator approval, or use Terminal. USB audio and
  video transfers aren’t supported.

Update Linux packages with `pacman`, `dnf` or `apt` as usual. Underlay
supplies the kernel, matching modules and guest tools for all four
distributions. See [how updates work](docs/architecture.md#guest-package-updates).

## Library and settings

Select a machine to change its **Sharing**, **Resources** or **Displays**,
or to manage **Snapshots**. Open **Settings** at the bottom of the sidebar
for options that apply across machines.

[Using Underlay](docs/using.md) covers the controls, shared folders,
Terminal commands, networking and disk recovery.

### Behave like the Mac

In **Settings → General → Mouse and trackpad**, enable **Behave like the Mac** to use macOS pointer acceleration and momentum scrolling in full screen. Mouse and trackpad scroll direction can be set separately. KDE Plasma is the live-tested target.

Build the app, `underlayd`, and the [guest kit](docs/building.md#guest-packages) from this same checkout. The guest agent configures the extra virtual mouse, so replacing only the Mac app is not enough.

## Building from source

See the [build guide](docs/building.md) for prerequisites, signing and
the first build. Use `make` for the full development app or `make host-only`
for the Mac components.

## Documentation

| Guide | What it covers |
|---|---|
| [Architecture](docs/architecture.md) | How the Mac app, virtual machine and Linux services work together |
| [First run](docs/first-run.md) | How setup detects a working desktop and recovers from interrupted installs |
| [Design decisions](docs/design.md) | Why Underlay boots its own kernel and how it handles graphics and input |
| [Security](docs/security.md) | What Linux can access on your Mac and what disk encryption protects |
| [Patches](docs/patches.md) | Changes to libkrun, virglrenderer, Mesa and the Linux kernel |
| [Benchmarking](docs/benchmarking.md) | How to measure startup, latency, frame delivery and power use |

## Support

Underlay is free. If it is useful to you, you can support its development on
[Ko-fi](https://ko-fi.com/seg6_).

## Licence

Underlay is licensed under the GNU General Public License, version 3. See
[LICENSE](LICENSE).

The patch series modify other projects and remain under those projects'
licences: `patches/libkrun` is Apache-2.0, `patches/mesa` and
`patches/virglrenderer` are MIT, and the kernel patches in `guest/kernel`
are GPL-2.0.

Underlay is an independent project. It is not affiliated with Arch Linux,
Arch Linux ARM, Fedora, Red Hat, Ubuntu, Canonical, Debian or Apple. Their
names are their owners' trademarks and are used here to say what the app
installs.
