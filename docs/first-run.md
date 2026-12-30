# First boot and setup recovery

If setup stops, click the console preview or **Open Linux** to see where
it stopped. The recovery steps depend on whether Underlay has started
Linux yet. For a new installation, follow the [installation guide](../README.md#installation).

## If setup stops

| What you see | What to do |
|---|---|
| Disk preparation failed | Open the build log, check the last error and retry. Cancelling during disk creation discards the incomplete machine once the disk writer stops. |
| A prompt to create an account | Enter your details in the Linux console. This happens when the guest didn’t receive them before setup closed. |
| Desktop installation failed | Check the last messages in the console. Save open work and choose **Restart and Retry**. Linux restarts and runs the installer again with the same account and disk. |
| Setup is waiting for a login screen | Open Linux and check whether packages are still installing. A slow installation can trigger a recovery prompt while the installer is still running. |

After Linux starts, **Finish Later** shuts it down and keeps the disk.
The next boot resumes any pending desktop installation. An imported disk
uses its own accounts and skips desktop installation.

Only root can read the desktop installer log at
`/var/lib/underlay/setup-desktop.log`. Check it before retrying. Each
attempt replaces the log, and a successful install removes it. Underlay
doesn’t record account creation in this log.

If you cancelled the macOS prompt to install the `underlay` command,
Linux setup continues. You can [install the command](using.md#terminal)
later in **Settings → General → Terminal**.

## How Underlay detects a working session

The library refreshes the console preview once per second. A console
frame alone can’t tell Underlay whether a desktop has started.

| Login mode | What Underlay waits for |
|---|---|
| Automatic desktop login | A Wayland socket and a running compositor for the same user. Plasma also needs its desktop shell. |
| Manual login with GNOME or Arch Plasma | The graphical login screen or an active desktop. The session class distinguishes the greeter from a signed-in user. |
| Manual login with other Plasma installations or Hyprland, or a console installation | An active `getty@tty1.service` and a frame from this boot. |

Every three seconds the Mac sends the agent a `setup-v1` request with a
fresh ID, the desktop and the login mode. Reconnecting invalidates pending
replies and command results. When the agent reports a graphical session,
the Mac checks it with the bundled CLI. After two missed replies the Mac
can run the same check directly, one probe at a time.

The latest frame on an attached output must be at least as recent as
the compositor’s start time. This works even if a static desktop hasn’t
redrawn since the agent reconnected. A final console frame can still
pass the timing check. For console logins, the frame must come from the
current boot.

Underlay offers recovery after a minute of silence or 90 seconds waiting
for the login screen. The installer keeps running until you choose an action.

## Verification

Run `bash guest/tests/firstboot.sh` for the setup script,
`cargo test --locked -p underlay-agent` on Linux for the guest service
and `swift test --package-path host` on the Mac for the setup flow.
See [manual checks](building.md#manual-checks) for tests with a running machine.
