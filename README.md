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

Linux uses your Mac’s GPU and gets multitouch input from the trackpad.
You can keep a Mac app on one display and Linux on another, or run Linux
in a window.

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
