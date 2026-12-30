<p align="center">
  <img src="site/media/icon.png" width="128" alt="">
</p>

<h1 align="center">Underlay</h1>

<p align="center">
  Linux on an Apple silicon Mac, full screen, as a single Mac app.
</p>

> **Personal fork.** This is Jon's custom build of [Underlay](https://github.com/seg6/underlay).
> `main` mirrors upstream; `personal` (the default branch) carries the local work below.
> Build/test details are in [LOCAL-FEATURES.md](LOCAL-FEATURES.md).

## Local branch work

These features are on `personal` and not upstream:

| Feature | Branch | What changed |
|---|---|---|
| Previews off | [`feat/previews-toggle`](https://github.com/jmstacey/underlay/tree/feat/previews-toggle) | Turning previews off stops captures, saves nothing, and removes existing `preview.png` files. Upstream merged a toggle, then removed it in `95fdc3e`. |
| 12 GiB default disk | [`fix/default-disk-12gib`](https://github.com/jmstacey/underlay/tree/fix/default-disk-12gib) | New machines start at 12 GiB, with a 12 GiB floor and 4 GiB steps; existing disks are never shrunk. Upstream starts at 128 GiB. |
| Behave like the Mac | [`feat/behave-like-mac-0.4.1`](https://github.com/jmstacey/underlay/tree/feat/behave-like-mac-0.4.1) | macOS pointer acceleration, momentum scrolling, and separate mouse/trackpad scroll direction in full screen. KDE Plasma is the tested target; rebuild the guest agent/kit with the app. The older [`feat/behave-like-mac`](https://github.com/jmstacey/underlay/tree/feat/behave-like-mac) branch is superseded. |
| Direct USB attachment | [`feat/usb-drive-handoff`](https://github.com/jmstacey/underlay/tree/feat/usb-drive-handoff) | Attach a USB device from the USB Devices menu with macOS administrator approval, in both the status menu and the app menu. Upstream discovers and returns devices but still needs a Terminal command to attach. The older [`feat/usb-menu`](https://github.com/jmstacey/underlay/tree/feat/usb-menu) branch is superseded. |
| Dual-cursor debug overlay | [`feat/cursor-debug`](https://github.com/jmstacey/underlay/tree/feat/cursor-debug) | Opt-in overlay that draws both pointers to diagnose drift. Local only. |
| Local libkrun 2 port | [`feat/libkrun-2`](https://github.com/jmstacey/underlay/tree/feat/libkrun-2) | Merged into `personal` (`df76f39`, 2026-12-28). Upstream 0.5.0 now has its own libkrun 2 port (`edc9f49`), so this port is pending reconciliation with upstream. |

### Retired branches

| Topic | Outcome | Archived |
|---|---|---|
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

</details>

Underlay runs Arch Linux, Fedora, Ubuntu or Debian in a virtual machine
and gives it the whole display, the keyboard and the trackpad. Linux renders on the Mac's
GPU at the panel's refresh rate. macOS keeps running underneath and
provides the drivers, the GPU and power management, and it is one
keystroke away.

You can create or import a machine without granting macOS permissions.
Enable **Accessibility** for system shortcuts and **Microphone** or **Camera**
as needed in **Settings → Permissions**. Camera sharing stays off until
you enable it for a machine.

On first run, hold **Control–Option–Command** and press **H**. Release
the keys to continue. This shortcut switches between Linux and macOS.
To practice again, open **Settings → Shortcuts → Practice Switching**.

Choose a distribution and desktop, then create a Linux account. Underlay
downloads the image, prepares the disk and shows the live Linux console
during installation. Click the preview to open Linux.

To add another machine, click **+** beside **Machines** or choose
**File → New Machine** (⌘N). You can browse distributions while Linux
runs. Underlay asks before powering off the running machine.

## Library and settings

Select a machine to see its current resources and sharing status in
**Overview**. **Sharing** controls folders, the camera and USB devices.
**Resources** covers processors, memory, disk, additional disks,
networking and nested virtualization. **Displays** sets a layout for this machine. **Snapshots**
saves and restores its disk while the machine is off.

Open **Settings** at the bottom of the sidebar for preferences that apply
across machines. Choose **Permissions**
for Mac access and Touch ID in Linux, **Integrations** for the clipboard,
Mac apps and port forwarding, or **Display Defaults** for the shared layout.
A restart prompt names the affected machine and the changes still pending.

To troubleshoot graphics or startup problems, open **Settings → General**
and choose **Review** under **Diagnostics**. You can inspect the report
before saving it locally. Underlay never sends it automatically.

If you’ve set up Touch ID on the Mac, Linux uses it by default for
administrator requests and screen unlock. You can still use your Linux
password. Saving a disk unlock key in Keychain is a separate choice.

By default, Linux displays the current Music or Spotify track and can
control playback. macOS may ask for permission the first time you use
a playback control. Turn this off in **Settings → Integrations**.

Nested virtualization is off by default because it can slow down Linux
even when no inner VM is running. To use KVM on a supported Mac, turn
on **Resources → Nested virtualization** and restart the machine.

## Features

| Area | What Underlay provides |
|---|---|
| Display | A Wayland desktop at the panel's native resolution and 120 Hz, paced by the Mac's vsync. External displays are supported. |
| Graphics | Vulkan 1.4 on the Mac's GPU through Venus and KosmicKrisp, and OpenGL 4.6 through Zink. |
| Input | Every key reaches Linux, including system shortcuts and media keys. The trackpad is passed through as a multitouch touchpad, so scrolling, tapping and gestures are handled by libinput. In full screen, **Behave like the Mac** can use macOS acceleration instead. |
| Distributions | Arch Linux, Fedora 45, Ubuntu 26.04 LTS and Debian 13, each installed from the distribution's own image and checked against its signature. A Linux disk image you already have can be imported. |
| Boot | Direct kernel boot on every distribution. Encrypted disks unlock before Linux starts its services. |
| Hardware | Sound, the microphone, networking, the battery, the lid, sleep, the clock and the time zone. |
| Storage | A sparse disk that grows on demand. New installations can use LUKS2 with a passphrase and optional Touch ID. Up to eight additional qcow2 or raw disks, either new or existing images, which Linux sees at `/dev/disk/by-id/virtio-NAME`. |
| Shared folders | Edit access under Sharing while Linux runs. Close files in Linux and retry if a folder is busy. Add up to four new folders per boot. Restart for additional folders or to reuse a removed name. |
| Camera and microphone | Set [camera sharing](docs/camera.md) per machine, even while it’s off. Microphone permission applies to all machines. Manage macOS access in **Settings → Permissions**. |
| Virtualization | Enable KVM under Resources for any distribution on supported Macs. |
| Clipboard | One clipboard for text and images, synchronised when switching between Linux and macOS. |
| Gamepads | Use up to four [Mac controllers](docs/peripherals.md) while Linux has focus. |
| Networking | Forward Linux ports to `localhost` on the Mac or [bridge to the LAN](docs/architecture.md#port-forwarding) without sudo. |
| Command line | `underlay CMD` runs a command in Linux from the Mac's terminal. `mac-open` in Linux opens a URL, a shared file or a Mac application. |
| Desktop integration | Mac applications in the Linux launcher, Linux notifications on the Mac, the Mac's media player exposed over MPRIS, and Touch ID for `sudo`, polkit and the lock screen. |
| Machines | Keep multiple installations and run one at a time. Choose GNOME, KDE Plasma or a console on any distribution. Arch Linux also offers Hyprland. |

### Known limitations

- [USB sharing](docs/peripherals.md) is available directly from the USB Devices menu with macOS administrator approval, or through a Terminal command. USB audio and video transfers are unsupported.
- Video decoding is not hardware accelerated.
- Machines made with the old Arch EFI boot path require their original version of Underlay.

## Requirements

- A Mac with Apple silicon
- macOS 27 or later
- A network connection for the first run, which downloads between 1 and 3 GB
  depending on the desktop chosen

## Installation

1. Download `Underlay.dmg` from the
   [latest release](https://github.com/seg6/underlay/releases/latest).
2. Drag Underlay to the Applications folder and open it.
3. macOS blocks the first launch. Allow it from Terminal:

   ```sh
   xattr -dr com.apple.quarantine /Applications/Underlay.app
   ```

   Or open System Settings, go to Privacy & Security and choose Open Anyway.
4. Follow the first-run window. Setup takes a few minutes, most of it
   downloading packages.

## Usage

Press **⌃⌥⌘W** to switch between full screen and resizable windows while
Linux is running. All Linux displays switch together. Your apps stay open
and each window returns to its previous size and position.

In full screen, push the pointer against the middle of the top edge and
choose **Exit Full Screen**. In a window, choose **Enter Full Screen** in
the toolbar. You can also use the Underlay menu bar icon on the Mac.

Underlay sends keys to Linux and reserves these Control-Option-Command shortcuts.

| Shortcut | Action |
|---|---|
| ⌃⌥⌘H | Switch between Linux and macOS |
| ⌃⌥⌘W | Enter or exit full screen |
| ⌃⌥⌘, | Open Underlay's settings |
| ⌃⌥⌘S | Suspend Linux and switch to macOS |
| ⌃⌥⌘R | Restart Linux |
| ⌃⌥⌘Q | Power off Linux and return to the library |
| ⌃⌥⌘D | Switch the display under the pointer between systems in full screen with multiple displays |
| ⌃⌥⌘F | Show or hide frame statistics |

Hold Control–Option–Command in Linux to see the keys for switching to
macOS, changing window mode, opening Settings, suspending, restarting
and powering off.
Open **Settings → Shortcuts** for the full list.

Closing a window leaves Underlay in the menu bar. Choose **Open Linux**
to return to a running machine. **Suspend** in Linux or Underlay pauses
the Linux desktop and leaves macOS awake. Choose **Resume Linux** or
press ⌃⌥⌘H to return. Linux system services can still run while suspended.
**Power Off** returns to the library. **Power Off Linux and Quit** exits Underlay.

During your first installation, you can add the `underlay` command to
Terminal on the Mac. You can also install it later in **Settings → General
→ Terminal**. Underlay creates a link at `/usr/local/bin/underlay` and
leaves existing files alone. Once Linux is running, try these commands in
Terminal.

```sh
underlay                  # a login shell in Linux
underlay make -j8         # run one command; the exit status is the command's
tar c . | underlay tar x  # pipes work in both directions
```

To protect a new machine, choose **Encrypt** under **Disk encryption** during setup. Keep
the disk passphrase safe. Changing your Linux password does not change it.
Encryption is available for all four distributions during creation.
Imported and existing disks are left as they are. [What encryption covers](docs/security.md#disk-encryption).

The guest is an ordinary installation of its distribution, updated with
`pacman`, `dnf` or `apt` as usual. Underlay supplies and updates the kernel,
its modules and the guest tools for every distribution.

### Behave like the Mac

In **Settings → General → Mouse and trackpad**, enable **Behave like the Mac** to use macOS pointer acceleration and momentum scrolling in full screen. Mouse and trackpad scroll direction can be set separately. KDE Plasma is the live-tested target.

Build the app, `underlayd`, and the [guest kit](docs/building.md#guest-packages) from this same branch. The guest agent configures the extra virtual mouse, so replacing only the Mac app is not enough.

## Building from source

Building needs Xcode's command-line tools, Rust and a few Homebrew
packages on the Mac, and an Arch Linux ARM machine for the guest kernel
and packages. [docs/building.md](docs/building.md) has the full
instructions.

```sh
vendor/build.sh     # libkrun, virglrenderer and KosmicKrisp with this project's patches
dist/dev-build.sh   # underlayd and the app
```

## Documentation

| Document | Contents |
|---|---|
| [Architecture](docs/architecture.md) | The components, the repository layout and how each subsystem works |
| [Building](docs/building.md) | Building the host, the guest packages, the disk image and the app bundle |
| [Design decisions](docs/design.md) | The significant technical choices and the alternatives that were considered |
| [Security](docs/security.md) | The trust boundary between the guest and the host |
| [Patches](docs/patches.md) | The patches carried on libkrun, virglrenderer, Mesa and the Linux kernel |
| [Benchmarking](docs/benchmarking.md) | The measurement harness and its suites |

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
