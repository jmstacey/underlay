# Design decisions

Underlay runs a Linux desktop in a VM. Linux owns the session, applications
and input settings. macOS owns the physical displays, devices and permissions.
The boundary matters most when you switch systems, plug in a display or
close the lid.

- [Boot and updates](#boot-and-updates)
- [Desktop integration](#desktop-integration)
- [Graphics](#graphics)
- [Displays and input](#displays-and-input)
- [Clipboard, sleep and idle time](#clipboard-sleep-and-idle-time)

See [Architecture](architecture.md) for the processes, protocols and file
locations, and [Patches](patches.md) for changes to upstream projects.

## Boot and updates

Underlay boots its own arm64 kernel directly. That gives every distribution
the same virtual hardware support, including display pacing, cursor handling
and battery reporting. It also lets the app start Linux at EL2 for nested
virtualization on supported Macs. The earlier firmware path could stall
before Linux started at EL2.

The cost is that Underlay has to ship the kernel, matching modules and
guest tools together. Installing a distribution kernel inside Linux won’t
change which kernel the VM boots. The distribution’s package manager
still updates the desktop, libraries and applications.

A kernel or tool update can leave the machine unable to start. Underlay
tries the new combination on a copy of the system disk and waits for
[health checks](architecture.md#guest-package-updates) before using it.
Rolling back the kernel and tools keeps your current files. Restoring a
disk snapshot also restores the files on that disk.

## Desktop integration

### Why install the desktop on first boot?

One base image per distribution can serve a console and several desktops.
The user downloads packages for the desktop they choose, from that
distribution’s repositories. This keeps the base image small but makes
first boot depend on the network and package mirrors.

Account creation finishes before desktop installation. If a package
transaction fails, [setup can retry](first-run.md) without asking for the
password again. Imported disks skip these steps and keep their accounts
and desktop configuration.

### Which parts need desktop-specific code?

A battery exposed through the Linux power supply subsystem works with
UPower and any desktop that reads it. Implementing a battery widget in
each desktop would make the same feature depend on several shell APIs.

| Mac feature | Linux interface |
|---|---|
| Battery and mains power | `power_supply` and UPower |
| Lid | `SW_LID` |
| Touch ID | PAM, with the Linux password as a fallback |
| Notifications | `org.freedesktop.Notifications` |
| Music and Spotify | MPRIS |
| Mac apps in the launcher | Desktop entries |
| Camera cutout | A D-Bus property on `org.underlay.Host` |

Some problems belong to a particular desktop. For example, after a
monitor disconnects, Plasma can leave all its panels on missing outputs.
Underlay checks for a panel on a connected output before moving one.
Hyprland needs an initial bar, launcher and key bindings. The installer
leaves existing configuration files in place.

### Why run a guest agent?

A virtual power button can open a confirmation dialog when the Mac app
is already quitting. The guest clock also stops while the Mac sleeps.
Waiting for network time leaves Linux with the wrong time after wake.

`underlay-agent` uses a vsock connection to receive shutdown requests
and set the clock after wake, even without a network connection. If the
agent is unavailable, the host falls back to the virtual power button.
The [security guide](security.md) describes which requests can travel
in the other direction and what macOS allows them to do.

## Graphics

### Why patch libkrun?

libkrun 2 provides the VM, virtual devices and display callbacks. Underlay
needs Core Audio on macOS, access to the guest’s display buffers and a
way to delay a guest page flip until the Mac can present the frame.
The [libkrun patches](patches.md#libkrun) supply these pieces. The Mac
adapter uses `DisplayContext` and `DisplayInfoWriter` to connect them
to the renderer.

### Vulkan through Venus and KosmicKrisp

Linux Vulkan applications send commands through Venus to virglrenderer.
On the Mac, KosmicKrisp translates Vulkan to Metal. OpenGL applications
use Zink, which translates OpenGL to Vulkan. Both paths use the same
driver and buffer sharing code.

Linux applications and compositors exchange buffers through dma-buf.
Metal has no matching Linux file descriptors or DRM format modifiers.
The [renderer patches](patches.md#virglrenderer) use shared memory
imported through `VK_EXT_external_memory_host` and expose only a linear
layout. This lets the compositor and host agree on the location of each
row of pixels.

Two limitations affect applications.

- Metal restricts array views of linear textures. KosmicKrisp allows
  these images as colour attachments but rejects input attachments.
- Without transform feedback, Zink advertises OpenGL 2.1 and GLES 2.0.
  Hyprland needs a newer GLES version. Underlay sets the reported versions
  to OpenGL 4.6 and GLES 3.2. The overrides don’t add transform feedback,
  so applications that rely on it can still fail.

### Why copy a frame into an IOSurface?

The VM process owns the guest’s display buffer. The Mac app owns the
window. A CPU copy of a high-resolution display at 120 Hz is expensive,
and the guest’s shared memory cannot be handed directly to Core Animation
as an IOSurface.

`underlayd` uses the GPU to copy changed pixels into an IOSurface.
The app receives a Mach message identifying the surface. For small
updates, it replaces only the affected [tiles](architecture.md#presentation).
When the compositor reports that the entire screen changed, the app
replaces the background layer in one operation.

### Frame pacing is driven by the Mac's display

The compositor uses page flip completion to decide when to draw again.
An independent guest timer drifts relative to the Mac display. A frame
can miss a refresh, or a second frame can replace it before it appears.

The kernel attaches a fence to each primary plane flush. libkrun holds
the fence while the frame is pending. The app supplies the refresh times
for that output, and `underlayd` schedules the fence release.

By default, the guest gets a 2 ms head start to begin its next frame.
After two consecutive round trips under 2.5 ms, the lead drops to 0.5 ms
to reduce replacements. A round trip of at least half a refresh period
restores the original lead. Each display adapts independently.

If the app stops reporting frames, a 50 ms deadline lets the guest keep
drawing. The [scrolling test](../tests/graphics/README.md#sustained-scrolling)
checks for repeated and replaced frames by sampling a visible marker
at each refresh.

## Displays and input

Underlay starts the VM with eight virtual outputs. Matching physical
displays to stable outputs lets Linux remember a layout across docking,
lid changes and reconnects. Linux sees an ordinary monitor connection or
disconnection when you switch one display between systems.

In full screen, the app forwards trackpad contacts and the physical click.
The virtual trackpad has the same dimensions as the Mac trackpad, so
libinput can interpret movement and gestures using Linux settings.
A mouse sends relative motion. macOS can still intercept system gestures.

A relative device cannot tell Linux where the Mac pointer was when you
switched. A separate [absolute pointer](architecture.md#trackpad-and-mouse)
places the cursor on entry and follows the Mac pointer in windowed mode.
When the compositor supplies a cursor plane, the app can move the cursor
without waiting for a full desktop redraw. A software cursor travels
with the desktop frame.

Volume and playback keys go to Linux while it has focus. Mac output volume
still limits how loud Linux can play. Brightness and keyboard backlight
keys stay with macOS because it controls the physical hardware.

## Clipboard, sleep and idle time

Continuous clipboard sharing would give a background machine each new
item you copy on the Mac. Underlay transfers the clipboard when you
switch systems. A password still on the clipboard can cross with you.
You can disable either direction in **Settings → Integrations**.

The guest needs to lock its session on sleep, but libkrun cannot restore
all the virtual devices after a kernel suspend. Underlay keeps logind’s
normal sleep notifications and replaces the final suspend step with a
[wait for the host](architecture.md#suspend). Linux services can keep
running. Waking the Mac resumes a session suspended by Mac sleep.
A session you suspended yourself waits for you to resume it.

Time spent working in macOS would otherwise count as inactivity in Linux.
The agent requests an idle inhibitor while Linux is in the background.
In the other direction, a video playing in Linux generates frames without
Mac input. After 30 seconds at 20 frames per second or more in front,
the app keeps the Mac display awake. A continuous animation can have
the same effect.
