//! `underlayd`: one Linux guest on libkrun, with its display, input and
//! devices wired to the Mac.
//!
//! The app starts it with the control socket and display service it has
//! set up (see `underlay-proto`). Without them it runs headless, which is
//! how the harness and development use it.

mod agent;
mod control;
mod display;
mod forward;
mod diskkey;
mod hostopen;
mod input;
mod krun;
mod mach;
mod lan;
mod pacing;
mod shaders;
mod shares;

use anyhow::{Context, Result, bail};
use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum Pace {
    Host,
    Guest,
}

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Guest kernel, a raw arm64 Image, booted directly.
    #[arg(long)]
    kernel: PathBuf,
    #[arg(long)]
    initrd: Option<PathBuf>,
    /// Kernel command line, with --kernel.
    #[arg(long, default_value = "console=hvc0 root=/dev/vda rw rootwait")]
    cmdline: String,
    /// Root disk image.
    #[arg(long)]
    disk: PathBuf,
    /// Another disk, after the root disk (/dev/vdb onwards):
    /// NAME=FORMAT:PATH, FORMAT raw or qcow2. NAME is the device's serial,
    /// so the guest has it at /dev/disk/by-id/virtio-NAME.
    #[arg(long = "data-disk", value_name = "NAME=FORMAT:PATH")]
    data_disks: Vec<DataDisk>,
    /// Another disk the guest cannot write: NAME=FORMAT:PATH.
    #[arg(long = "data-disk-ro", value_name = "NAME=FORMAT:PATH")]
    data_disks_ro: Vec<DataDisk>,
    #[arg(long, default_value_t = 6)]
    cpus: u8,
    /// Guest memory in MiB.
    #[arg(long, default_value_t = 8192)]
    memory: u32,
    /// Use libkrun’s default page reporting for diagnostic comparisons.
    #[arg(long)]
    no_reclaim_memory: bool,
    /// Expose EL2 to Linux for KVM on supported Apple Silicon.
    #[arg(long)]
    nested: bool,
    /// Displays, as WIDTHxHEIGHT[@HZ][/WIDTHxHEIGHT mm][,off], one scanout
    /// each in order. The app turns them on and off as screens come and go;
    /// ",off" starts one disconnected. The size in millimetres goes into
    /// the display's EDID, from which the guest's desktops choose a scale.
    #[arg(long = "display", default_value = "2560x1440@120")]
    displays: Vec<DisplayMode>,
    /// Gives the guest a multitouch touchpad of this surface, WIDTHxHEIGHT
    /// in hundredths of a millimetre, which the app feeds the Mac's
    /// trackpad to.
    #[arg(long, value_parser = parse_size)]
    touchpad: Option<(i32, i32)>,
    /// Network through a vfkit-style unixgram socket (gvproxy -listen-vfkit).
    #[arg(long)]
    net: Option<PathBuf>,
    /// Use an existing socket_vmnet bridge in place of gvproxy.
    #[arg(long, conflicts_with_all = ["net", "forward"])]
    bridge_socket: Option<PathBuf>,
    /// Where KosmicKrisp logs the shaders it compiles; compiled again at
    /// start so Metal's cache has them before the guest asks (shaders.rs).
    #[arg(long)]
    shader_log: Option<PathBuf>,
    /// More shader sources to compile at start, as the log holds them.
    #[arg(long = "shader-seed")]
    shader_seeds: Vec<PathBuf>,
    /// Enable live folder changes on the authenticated app control channel.
    #[arg(long, requires = "control")]
    live_shares: bool,
    /// Shares a host directory as virtiofs: TAG=PATH.
    #[arg(long = "share")]
    shares: Vec<String>,
    /// The user and group every file in a shared folder belongs to in the
    /// guest: UID:GID.
    #[arg(long, value_name = "UID:GID", default_value = "1000:1000", value_parser = parse_owner)]
    share_owner: (u32, u32),
    /// Shares a host directory as virtiofs that the guest cannot write:
    /// TAG=PATH. The app shares its package repository this way.
    #[arg(long = "share-ro")]
    shares_ro: Vec<String>,
    /// gvproxy's API socket (its -listen): the Mac's localhost is then
    /// forwarded to every port something in the guest listens on.
    #[arg(long)]
    forward: Option<PathBuf>,
    /// A socket to make, whose connections reach the guest's agent: the
    /// `underlay` command runs commands in the guest through it. The
    /// shared folders are listed beside it, in PATH.shares, for that
    /// command to place itself.
    #[arg(long)]
    exec: Option<PathBuf>,
    /// Local socket for explicit USB device offers to the guest.
    #[arg(long)]
    usb: Option<PathBuf>,
    /// Private, unique per boot. No stream until the user grants access.
    #[arg(long)]
    webcam: Option<PathBuf>,
    /// Lets the guest have the Mac open a web address, or show a shared
    /// file in the Finder (`mac-open` there).
    #[arg(long)]
    host_open: bool,
    /// A folder listing the Mac's applications the guest may open or bring
    /// to the front (`mac-open --app`): `apps.tsv` and an icon for each.
    #[arg(long, value_name = "DIR")]
    mac_apps: Option<PathBuf>,
    /// Provision just this LUKS volume in the isolated installer. Read
    /// the random key and recovery passphrase from the app's stdin pipe.
    #[arg(long, requires = "initrd", conflicts_with_all = ["unlock_volume", "disk_key_file", "disk_pass_file"])]
    create_volume: Option<String>,
    /// Let the app answer early boot requests only for this LUKS volume.
    #[arg(long, requires = "initrd", conflicts_with_all = ["disk_key_file", "disk_pass_file"])]
    unlock_volume: Option<String>,
    /// A file holding the key of the guest's encrypted disk, for its
    /// initramfs, in place of asking the app (and so the keychain).
    #[arg(long, value_name = "FILE")]
    disk_key_file: Option<PathBuf>,
    /// A file holding the passphrase of the guest's encrypted disk: tried
    /// after the key, and given with it when the disk is first encrypted.
    #[arg(long, value_name = "FILE")]
    disk_pass_file: Option<PathBuf>,
    /// Where the guest console goes.
    #[arg(long)]
    console: Option<PathBuf>,
    /// The app's control socket.
    #[arg(long)]
    control: Option<PathBuf>,
    /// The Mach service the app checked in for display frames.
    #[arg(long)]
    display_service: Option<String>,
    /// Vulkan ICD manifest for the host GPU driver.
    #[arg(long)]
    icd: Option<PathBuf>,
    /// libkrun log level, 0 (off) to 5 (trace).
    #[arg(long, default_value_t = 2)]
    krun_log: u32,
    /// What paces the guest's frames: the Mac's display, through the app
    /// (needs a guest booted with virtio_gpu.host_vblank=1), or the guest's
    /// own vblank timer.
    #[arg(long, value_enum, default_value_t = Pace::Host)]
    pace: Pace,
}

/// The most data disks a guest gets, besides its root disk.
const MAX_DATA_DISKS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
struct DataDisk {
    name: String,
    format: u32,
    path: PathBuf,
}

impl std::str::FromStr for DataDisk {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || format!("{s:?} is not NAME=FORMAT:PATH");
        let (name, rest) = s.split_once('=').ok_or_else(bad)?;
        let (format, path) = rest.split_once(':').ok_or_else(bad)?;
        // virtio-blk serials are 20 bytes, and "root" is the root disk's.
        let ok = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if name.is_empty() || name.len() > 20 || !name.chars().all(ok) || name.eq_ignore_ascii_case("root") {
            return Err(format!(
                "{name:?}: a disk's name is 1 to 20 letters, digits, - or _, and not \"root\""
            ));
        }
        let format = match format {
            "raw" => krun::KRUN_DISK_FORMAT_RAW,
            "qcow2" => krun::KRUN_DISK_FORMAT_QCOW2,
            _ => return Err(format!("{format:?}: a disk's format is raw or qcow2")),
        };
        if path.is_empty() {
            return Err(bad());
        }
        Ok(DataDisk {
            name: name.to_owned(),
            format,
            path: PathBuf::from(path),
        })
    }
}

/// The data disks in the order the guest gets them, read-write ones
/// first; each name once.
fn data_disks(args: &Args) -> Result<Vec<(&DataDisk, bool)>> {
    let all: Vec<_> = (args.data_disks.iter().map(|d| (d, false)))
        .chain(args.data_disks_ro.iter().map(|d| (d, true)))
        .collect();
    if all.len() > MAX_DATA_DISKS {
        bail!("at most {MAX_DATA_DISKS} data disks");
    }
    let mut names = std::collections::HashSet::new();
    for (d, _) in &all {
        if !names.insert(d.name.to_ascii_lowercase()) {
            bail!("two data disks are named {:?}", d.name);
        }
    }
    Ok(all)
}

#[derive(Clone, Copy)]
struct DisplayMode {
    width: u32,
    height: u32,
    hz: u32,
    /// Physical size in millimetres; (0, 0) for unknown.
    mm: (u16, u16),
    on: bool,
}

impl std::str::FromStr for DisplayMode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || format!("{s:?} is not WIDTHxHEIGHT[@HZ][/WIDTHxHEIGHT][,off]");
        let (mode, on) = match s.strip_suffix(",off") {
            Some(m) => (m, false),
            None => (s, true),
        };
        let (mode, mm) = match mode.split_once('/') {
            Some((mode, mm)) => {
                let (w, h) = mm.split_once('x').ok_or_else(bad)?;
                let p = |v: &str| v.parse::<u16>().map_err(|_| bad());
                (mode, (p(w)?, p(h)?))
            }
            None => (mode, (0, 0)),
        };
        let (size, hz) = mode.split_once('@').unwrap_or((mode, "60"));
        let (w, h) = size.split_once('x').ok_or_else(bad)?;
        let p = |v: &str| v.parse::<u32>().ok().filter(|&n| n > 0).ok_or_else(bad);
        Ok(DisplayMode {
            width: p(w)?,
            height: p(h)?,
            hz: p(hz)?,
            mm,
            on,
        })
    }
}

fn parse_size(s: &str) -> Result<(i32, i32), String> {
    let bad = || format!("{s:?} is not WIDTHxHEIGHT");
    let (w, h) = s.split_once('x').ok_or_else(bad)?;
    let p = |v: &str| v.parse::<i32>().ok().filter(|&n| n > 0).ok_or_else(bad);
    Ok((p(w)?, p(h)?))
}

/// Takes an exclusive lock on the disk image for as long as the process
/// lives, so a second VM cannot boot the same disk and corrupt it. libkrun
/// opens the image itself; the lock is on a descriptor of our own, which
/// is never closed.
fn lock_disk(path: &Path) -> Result<()> {
    match try_lock(path, libc::LOCK_EX) {
        Err(e) if e.downcast_ref::<std::io::Error>().and_then(|e| e.raw_os_error()) == Some(libc::EWOULDBLOCK) => {
            eprintln!("Error: {} is in use by another VM", path.display());
            std::process::exit(underlay_proto::DISK_IN_USE_EXIT_CODE.into());
        }
        r => r,
    }
}

/// As `lock_disk`, for a data disk: VMs that only read one may share it,
/// one that writes it has it alone. Its root disk, too, is not a data
/// disk's (flock's locks are a descriptor's, not the process's).
fn lock_data_disk(path: &Path, read_only: bool) -> Result<()> {
    try_lock(path, if read_only { libc::LOCK_SH } else { libc::LOCK_EX }).map_err(|e| {
        match e.downcast_ref::<std::io::Error>().and_then(|e| e.raw_os_error()) {
            Some(libc::EWOULDBLOCK) => anyhow::anyhow!(
                "{} is in use by another virtual machine. Shut it down, or detach the disk in Resources.",
                path.display()
            ),
            _ => e,
        }
    })
}

fn try_lock(path: &Path, how: libc::c_int) -> Result<()> {
    use std::os::fd::AsRawFd;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    // SAFETY: flock on a descriptor we own.
    if unsafe { libc::flock(file.as_raw_fd(), how | libc::LOCK_NB) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    std::mem::forget(file);
    Ok(())
}

fn parse_owner(s: &str) -> Result<(u32, u32), String> {
    let (uid, gid) = s.split_once(':').ok_or("not UID:GID")?;
    Ok((uid.parse().map_err(|_| "not a user number")?, gid.parse().map_err(|_| "not a group number")?))
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = Args::parse();
    let shares = shares::parse(&args.shares, &args.shares_ro)?;
    let extra = data_disks(&args)?;
    if args.displays.len() > underlay_proto::MAX_SCANOUTS as usize {
        bail!("at most {} displays", underlay_proto::MAX_SCANOUTS);
    }

    // Without --icd: the one in the app this is a helper of, and only then
    // the one in the tree it was built from, which no other Mac has.
    let icd = args.icd.clone().unwrap_or_else(|| {
        let bundled = std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.parent()?.join("Resources/vulkan/kosmickrisp_icd.json")))
            .filter(|p| p.exists());
        bundled.unwrap_or_else(|| {
            PathBuf::from(env!("UNDERLAY_VENDOR_PREFIX")).join("share/vulkan/icd.d/kosmickrisp_mesa_icd.aarch64.json")
        })
    });
    if !icd.exists() {
        bail!("no Vulkan ICD at {}", icd.display());
    }
    // SAFETY: still single-threaded; the Vulkan loader reads this when
    // the VM starts virglrenderer.
    unsafe { std::env::set_var("VK_DRIVER_FILES", &icd) };
    shaders::configure_cache();
    shaders::count();
    if let Some(log) = &args.shader_log {
        shaders::start(log, &args.shader_seeds);
    }

    // The app's end of things first: if it is gone there is nothing to show.
    let sink = args.display_service.as_deref().map(mach::Sink::look_up).transpose()?;
    let control = args.control.as_deref().map(control::Control::connect).transpose()?;
    krun::vm::init_log(args.krun_log)?;
    let mut vm = krun::vm::Builder::new(args.cpus, args.memory, args.nested, underlay_proto::RESET_EXIT_CODE)?;
    vm.payload(&args.kernel, args.initrd.as_deref(), &args.cmdline)?;
    vm.utilities(!args.no_reclaim_memory)?;

    let states = (args.displays.iter().enumerate())
        .map(|(i, d)| underlay_proto::DisplayState {
            scanout: i as u32,
            enabled: d.on,
            width: d.width,
            height: d.height,
            refresh_hz: d.hz,
            width_mm: d.mm.0,
            height_mm: d.mm.1,
        })
        .collect();
    let displays: &'static display::Displays = Box::leak(Box::new(display::Displays::new(states)?));
    // Without an app there is nobody to say when a frame is shown.
    let presents = match (&args.pace, &args.control) {
        (Pace::Host, Some(_)) => Some(pacing::Presents::new()?),
        _ => None,
    };
    display::attach(&mut vm, displays, presents, sink)?;
    let inputs = input::attach(&mut vm, args.touchpad)?;

    lock_disk(&args.disk)?;
    vm.disk("root", &args.disk, krun::KRUN_DISK_FORMAT_RAW, false)?;
    // Root stays /dev/vda. Use the specified data format, never probe it.
    for (d, read_only) in extra {
        lock_data_disk(&d.path, read_only)?;
        vm.disk(&d.name, &d.path, d.format, read_only)?;
        let access = if read_only { "read-only" } else { "read-write" };
        log::info!("disk {} ({access}): {}", d.name, d.path.display());
    }
    if let Some(socket) = &args.bridge_socket {
        lan::attach(&mut vm, socket, &args.disk)?;
    }
    if let Some(net) = &args.net {
        vm.proxy(net)?;
    }
    // Sound plays through the Mac's default output (patch 0012); a unit is
    // opened only while the guest has a stream prepared.
    vm.sound()?;
    let agent = agent::Agent::listen()?;
    // v1 enabled TSI implicitly when there was no virtio-net device.
    let mut vsock = krun::vm::Vsock::new(args.bridge_socket.is_none() && args.net.is_none())?;
    vsock.port(underlay_proto::agent::PORT, &agent.path, false)?;
    if let Some(api) = &args.forward {
        agent.set_forward(api.clone());
    }
    // The Mac's folders the guest has, by the name under /mnt/mac.
    let (mac_shares, live) = shares::live::install(&shares, args.exec.as_deref(), args.live_shares, args.share_owner)?;
    if let Some(path) = &args.exec {
        let _ = std::fs::remove_file(path);
        vsock.port(underlay_proto::exec::PORT, path, true)?;
    }
    if let Some(path) = &args.webcam
        && let Err(error) = vsock.port(underlay_proto::WEBCAM_PORT, path, true)
    {
        log::warn!("camera sharing unavailable for this boot: {error:#}");
    }
    if let Some(path) = &args.usb {
        let _ = std::fs::remove_file(path);
        vsock.port(underlay_proto::usb::PORT, path, true)?;
    }
    if let Some(keys) = diskkey::Keys::from_args(&args)? {
        vsock.port(underlay_proto::exec::DISK_PORT, &diskkey::listen(agent, keys)?, false)?;
    }
    if args.host_open {
        let path = hostopen::listen(mac_shares, args.mac_apps.clone())?;
        vsock.port(underlay_proto::exec::OPEN_PORT, &path, false)?;
    }
    vm.vsock(vsock);

    // A Mac folder's files belong to the Mac's user, whose ids mean nothing
    // in the guest. There they all have one owner, the guest's first
    // account unless told otherwise: with one owner, not whoever asks, the
    // guest can cache what it learns of a file, which is most of what
    // makes a shared folder quick.
    if live {
        anyhow::ensure!(
            !shares.iter().any(|s| s.tag.starts_with("underlay-slot-")),
            "reserved live share tag"
        );
        for slot in 0..shares::live::SLOTS {
            vm.empty_share(&format!("underlay-slot-{slot}"))?;
        }
    }
    for shares::Share { tag, path, read_only } in shares {
        // The simplified semantics: the guest's users can write where the
        // Mac's can, and nothing is recorded in extended attributes.
        vm.share(tag, path, read_only, args.share_owner)?;
    }

    let vm = vm.build(args.console.as_deref())?;
    if let Some(control) = control {
        agent.set_app(control.writer()?);
        shaders::report(agent);
        control.serve(inputs, displays, presents, agent, vm.handle()?);
    }

    log::info!("starting the guest: {} vCPUs, {} MiB", args.cpus, args.memory);
    // Returns only on failure; a guest power-off exits the process.
    vm.run()
}

#[cfg(test)]
mod boot_tests {
    use super::*;

    #[test]
    fn all_machines_require_a_kernel() {
        let args = ["underlayd", "--disk", "disk.img", "--nested"];
        assert!(Args::try_parse_from(&args[..3]).is_err());
        let error = Args::try_parse_from(args).err().unwrap();
        assert_eq!(error.kind(), clap::error::ErrorKind::MissingRequiredArgument);
        assert!(error.to_string().contains("--kernel"));
        let direct = Args::try_parse_from(args.into_iter().chain(["--kernel", "Image"])).unwrap();
        assert!(direct.nested);
    }

    #[test]
    fn data_disks_name_format_and_path() {
        let base = ["underlayd", "--kernel", "Image", "--disk", "disk.img"];
        let parse = |more: &[&str]| Args::try_parse_from(base.iter().chain(more.iter()));
        let a = parse(&[
            "--data-disk",
            "data=qcow2:/Volumes/A B/x=y:z.qcow2",
            "--data-disk-ro",
            "iso_1=raw:/tmp/r.img",
        ])
        .unwrap();
        let all = data_disks(&a).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].0.name, "data");
        assert_eq!(all[0].0.format, krun::KRUN_DISK_FORMAT_QCOW2);
        assert_eq!(all[0].0.path, PathBuf::from("/Volumes/A B/x=y:z.qcow2"));
        assert!(!all[0].1);
        assert_eq!(all[1].0.format, krun::KRUN_DISK_FORMAT_RAW);
        assert!(all[1].1);

        for bad in ["root=raw:/x", "=raw:/x", "a b=raw:/x", "x=vmdk:/x", "x=raw:", "x:raw=/x", "abcdefghijklmnopqrstu=raw:/x"] {
            assert!(parse(&["--data-disk", bad]).is_err(), "{bad}");
        }
        let twice = parse(&["--data-disk", "d=raw:/a", "--data-disk-ro", "D=raw:/b"]).unwrap();
        assert!(data_disks(&twice).is_err());
        let many: Vec<String> = (0..=MAX_DATA_DISKS).map(|i| format!("d{i}=raw:/d{i}")).collect();
        let many: Vec<&str> = many.iter().flat_map(|d| ["--data-disk", d.as_str()]).collect();
        assert!(data_disks(&parse(&many).unwrap()).is_err());
    }

    #[test]
    fn read_only_data_disks_share_a_lock() {
        let dir = std::env::temp_dir().join(format!("underlayd-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (shared, alone) = (dir.join("shared.img"), dir.join("alone.img"));
        std::fs::write(&shared, [0u8; 512]).unwrap();
        std::fs::write(&alone, [0u8; 512]).unwrap();
        lock_data_disk(&shared, true).unwrap();
        lock_data_disk(&shared, true).unwrap();
        assert!(lock_data_disk(&shared, false).unwrap_err().to_string().contains("in use"));
        lock_data_disk(&alone, false).unwrap();
        assert!(lock_data_disk(&alone, true).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
