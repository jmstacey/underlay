# Using Underlay

Press **⌃⌥⌘H** to switch between Linux and macOS. Both systems keep
running. If you forget the shortcut, hold **Control, Option and Command**
in Linux to see the controls. The [shortcut list](../README.md#usage)
is also in **Settings → Shortcuts**.

## Windows and displays

Press **⌃⌥⌘W** to switch all Linux displays between full screen and
windows. Each window remembers its size and position. You can also move
the pointer to the middle of the top edge and choose **Exit Full Screen**,
or choose **Enter Full Screen** in the window toolbar.

With multiple displays, press **⌃⌥⌘D** in full screen to switch just
the screen under the pointer. To choose which screens Linux uses at
startup, select the machine and open **Displays**. Machines without a
custom layout follow **Settings → Display Defaults**.

Closing a window leaves Underlay in the menu bar. Choose **Open Linux**
to go back. **Suspend** pauses the Linux desktop while macOS stays awake.
Linux services can still run. Choose **Resume Linux** or press **⌃⌥⌘H**
to return. **Power Off** takes you back to the library. **Power Off Linux
and Quit** also closes Underlay.

## Machines

Click **+** beside **Machines** or choose **File → New Machine**.
You can browse distributions while Linux runs. Only one machine can run
at a time, so save your work before accepting a request to power it off.

### Import a disk

Choose a raw or qcow2 image of an ARM64 Linux system that uses systemd.
Only import a disk you trust. Underlay can’t verify where it came from.
Underlay copies the disk, prepares the copy for direct boot and installs
its guest tools.
Your original stays unchanged. Sign in with an existing Linux account.

### Disk encryption

When you create a machine, choose **Encrypt** under **Disk encryption**.
Keep the disk passphrase somewhere safe. Changing your Linux password
won’t change the passphrase. Underlay can save a separate key in
Keychain so you can unlock the disk with Touch ID. Keep the passphrase
even if you save a key. You’ll need it to open a backup on another Mac.

This option applies to new installations on all four distributions.
It leaves existing and imported disks alone.
[What LUKS2 protects and how recovery works](security.md#disk-encryption).

### Storage and snapshots

Under **Resources**, you can grow the system disk and attach up to eight
additional disks. Create a new qcow2 image or attach an existing raw or
qcow2 image. Disk space on the Mac grows as Linux writes to a new image.
Mount additional disks in Linux using `/dev/disk/by-id/virtio-NAME`.

Power off the machine before taking or restoring a snapshot. Restoring
one replaces the system disk and discards changes made since the
snapshot. Additional disks and shared Mac folders keep their current
contents. Take a new snapshot first if you want to keep both versions.

### Kernel rollback

To try a previous kernel and tools with your current files, power off
Linux and open **Snapshots → Next boot**. Choose **Roll back** if a
previous version is available. This pauses automatic updates. To pause
without changing versions, choose **Pin current platform**. Choose
**Update automatically** to resume updates.

### Networking and virtualization

On the shared network, enable port forwarding in **Settings → Integrations**
to reach Linux services on your Mac at `localhost` on ports 1024 and above.
For example, start `python3 -m http.server 8000` in a Linux folder you
want to serve, then open `http://localhost:8000` on the Mac.

To give Linux its own address on the local network, choose **Bridged via**
and an interface in **Resources**. [Bridging](architecture.md#port-forwarding)
turns off Underlay’s port forwarding.

To use KVM inside Linux on a supported Mac, turn on **Resources → Nested
virtualization** and restart the machine. Leave it off unless you need
it. It can slow down Linux even when no inner VM is running.

## Sharing

Open **Sharing** on a machine to add Mac folders, set their access or
stop sharing them. Linux sees them under `/mnt/mac`. You can add four
new folders per boot. Restart Linux to add more or reuse a removed name.

If Linux has a folder open, the previous access may stay in effect.
Close files and terminals using it, then retry. Power off the machine
to end access immediately. Linux keeps any files already copied.

[Camera sharing](camera.md) starts off for each machine. Microphone
permission applies to all machines. For external devices, see
[USB sharing and gamepads](peripherals.md).

## Terminal

Install the `underlay` command during the first installation or later in
**Settings → General → Terminal**. Underlay adds a link at
`/usr/local/bin/underlay` and leaves any existing file alone.

With Linux running, open Terminal on your Mac. If you’re in a shared
project folder, the Linux command starts in that folder.

```sh
underlay                    # Open a Linux login shell
underlay make -j8           # Run a build and return its exit status
underlay uname -r | pbcopy  # Copy the Linux kernel version on the Mac
```

From Linux, use `mac-open https://example.org` to open a link in your
Mac browser. In a shared folder, run `mac-open .` to show the folder in
Finder. Passing a file selects it in Finder without opening it.

Choose Mac apps in **Settings → Integrations** to add them to the Linux
launcher. Run `mac-open --apps` to list them and `mac-open --app ID` to
open one.

## Permissions and shortcuts

If **⌘Tab** still switches Mac apps while Linux is in front, check
**Settings → Permissions → Accessibility**. If you changed builds and
Underlay already appears enabled, remove it from the Accessibility list
in macOS System Settings and add the copy you’re running.

When Touch ID is set up on the Mac, Linux can use it by default for
`sudo`, polkit and screen unlock. Your Linux password still works.
Change this in **Settings → Permissions**. Unlocking an encrypted disk
at startup uses a [separate key](#disk-encryption).

Linux can show the current track from Music or Spotify and control
playback. The first time you use a playback control, macOS may ask for
permission. Turn this feature off in **Settings → Integrations**.

## Diagnostics

For startup or graphics problems, open **Settings → General → Diagnostics**
and choose **Review**. Check the report before saving or sharing it.
Underlay never sends it automatically.
