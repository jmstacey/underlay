# Benchmarking

Use `underlay-bench` on the Mac to compare idle CPU use, battery drain,
boot time, frame delivery and input latency. Keep the machine, guest
image, power source and workload the same between runs. Give each build
a distinct `--label` where the suite supports it.

For a controlled Wayland workload on disposable disks, see
[Graphics comparisons](../tests/graphics/README.md).

## Results

Each run writes measurements to
`local/results/<suite>-<label>-<unix time>.json`. Use `--out` to choose
another directory. The report includes the Mac model, macOS build,
power source and Git commit. A `-dirty` suffix means tracked files
had local changes. Git ignores the `local/` directory.

When available, the report also records the bundled guest kit and
the image version. The kit packaged with the app can differ from the
version running in the VM.

A run that is too short, or that lacks a required data source, is marked
*unofficial* in its result file and in the printed summary. Missing data
is recorded as missing and never as zero. If the target exits, gaps in the trace
show when sampling stopped.

## Power measurements

Package power and kernel wakeup counts come from `powermetrics`, which
requires root. Choose one of these options.

- Run the harness under `sudo`.
- Run `sudo dist/allow-powermetrics.sh` once. It installs a wrapper that
  can only read `powermetrics` the way the harness does, and allows the
  current account to run it without a password.

## Suites

| Suite | Measures | Official run requires |
|---|---|---|
| `idle` | CPU use and idle wakeups of the target process from `top`, and package power and kernel wakeups from `powermetrics` | Ten minutes, with `powermetrics` |
| `drain` | Battery charge, voltage and current from IOKit once a minute for an hour. The suite refuses to run on mains power. | Running on battery |
| `drain-light` | The same as `drain`, with a workload command run once a minute (`--workload`) | Running on battery |
| `frames` | Which frame each vsync displayed: frames per second, frame time percentiles, frames replaced before being shown, repeated vsyncs, and the time from the guest's flush to the app and to the display | A workload, and at least one minute |
| `boot` | Seconds from launch to the kernel's first line, to systemd, to the login prompt on screen and to the serial console prompt, then the time to shut down | Three boots |
| `gpu` | That the guest has a hardware Vulkan device, that the compositor renders on it, and the frame delivery of `vkcube` | One minute |
| `latency` | For synthetic key presses or pointer motion: the time from the event to the app sending it, to the guest's response reaching the host, and to the following vsync | 200 samples |

## Usage

Build the harness on the Mac.

```sh
cargo build --release --locked -p underlay-bench
```

### Idle cost

```sh
# Record ten minutes on macOS with Linux stopped.
./target/release/underlay-bench idle --label native --powermetrics

# Start Linux, then compare it with the most recent native run.
baseline=$(ls -t local/results/idle-native-*.json | head -n 1)
./target/release/underlay-bench idle --label underlay --target underlayd \
    --powermetrics --baseline "$baseline"
```

### Battery drain

```sh
./target/release/underlay-bench drain --label native
./target/release/underlay-bench drain --label light --workload ./workload.sh
```

### Boot time

The default command launches `target/Underlay.app/Contents/MacOS/Underlay`
and watches `~/Library/Logs/Underlay/console.log`. The command must start
the machine and stop it on SIGTERM. If it only opens the library, use
`--command` to supply a launcher for your test machine. Use `--console`
if it writes the serial log elsewhere.

```sh
./target/release/underlay-bench boot --label underlay
```

Milestones that the console does not show, such as those of a kernel
booted with `quiet`, are recorded as missing.

### Frame delivery

Start Linux first. The harness records when each guest frame reaches a
layer and when the display refreshes. The example uses an SSH host named
`guest` with `es2gears_wayland` installed and access to the Wayland session.

```sh
./target/release/underlay-bench frames --label underlay \
    --workload "ssh guest 'timeout 75 es2gears_wayland -fullscreen'"

# Reanalyse the most recent trace.
trace=$(ls -t local/results/frames-underlay-*.csv | head -n 1)
./target/release/underlay-bench frames --trace "$trace"
```

A trace can also be started and stopped by hand with ⌃⌥⌘T.

### Latency

A terminal must have focus in the guest, and the terminal that runs the
harness needs the Accessibility permission on the Mac.

```sh
./target/release/underlay-bench latency --kind key
./target/release/underlay-bench latency --kind pointer
```

Samples that arrive while the guest is already drawing a frame are
discarded.

### GPU

```sh
./target/release/underlay-bench gpu --guest "ssh guest"
```

`--guest` is a command that runs its arguments inside the guest. A
Hyprland session must be running there.
