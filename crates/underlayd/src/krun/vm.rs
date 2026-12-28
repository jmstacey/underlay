//! libkrun 2 VM assembly. Signatures and ownership follow the pinned libkrun.h.

use anyhow::{Context, Result, bail};
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, BorrowedFd, IntoRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{NonNull, null_mut};

const KERNEL_FORMAT_RAW: u32 = 1;
const FREE_PAGE_REPORTING_REPLACE: u32 = 1;
const PERMISSION_SIMPLIFIED_FIXED_OWNER: u32 = 2;
const CACHE_KEEP_UNCHANGED: u32 = 3;
const TSI_HIJACK_INET: u32 = 1;
const NET_FLAG_VFKIT: u32 = 1;
const COMPAT_NET_FEATURES: u32 =
    (1 << 0) | (1 << 1) | (1 << 7) | (1 << 8) | (1 << 10) | (1 << 11) | (1 << 12) | (1 << 14);

type Ptr = *mut c_void;
type Destroy = unsafe extern "C" fn(Ptr);

#[repr(C)]
#[derive(Clone, Copy)]
struct Bytes {
    data: *const u8,
    len: usize,
}

impl Bytes {
    fn new(bytes: &[u8]) -> Self {
        Self {
            data: bytes.as_ptr(),
            len: bytes.len(),
        }
    }

    fn string(s: &str) -> Self {
        Self::new(s.as_bytes())
    }

    fn path(path: &Path) -> Self {
        Self::new(path.as_os_str().as_bytes())
    }

    const ABSENT: Self = Self {
        data: std::ptr::null(),
        len: 0,
    };
}

#[repr(C)]
struct TermSize {
    cols: u16,
    rows: u16,
}

unsafe extern "C" {
    fn krun_init_log(target: c_int, level: u32, style: u32, options: u32, err: *mut Ptr) -> u64;
    fn krun_error_result(handle: Ptr) -> u64;
    fn krun_error_message(handle: Ptr, writer: Ptr);
    fn krun_error_destroy(handle: Ptr);
    fn krun_check_nested_virt() -> bool;
    fn krun_vmm_builder_new() -> Ptr;
    fn krun_vmm_builder_destroy(builder: Ptr);
    fn krun_vmm_builder_vcpus(builder: Ptr, count: u8, err: *mut Ptr) -> u64;
    fn krun_vmm_builder_ram_mib(builder: Ptr, mib: u32, err: *mut Ptr) -> u64;
    fn krun_vmm_builder_nested_virt(builder: Ptr, enabled: bool);
    fn krun_vmm_builder_reset_exit_code(builder: Ptr, code: u8);
    fn krun_vmm_builder_shutdown_support(builder: Ptr, enabled: bool);
    fn krun_vmm_builder_payload(builder: Ptr, payload: Ptr);
    fn krun_vmm_builder_devices(builder: Ptr, devices: Ptr);
    fn krun_vmm_builder_build(builder: Ptr, err: *mut Ptr) -> Ptr;
    fn krun_payload_load_external(kernel: Bytes, format: u32, initrd: Bytes, cmdline: Bytes, err: *mut Ptr) -> Ptr;
    fn krun_payload_destroy(payload: Ptr);
    fn krun_mmio_device_manager_new() -> Ptr;
    fn krun_mmio_device_manager_destroy(devices: Ptr);
    fn krun_mmio_device_manager_add(devices: Ptr, device: Ptr);
    fn krun_vmm_destroy(vm: Ptr);
    fn krun_vmm_handle(vm: Ptr, err: *mut Ptr) -> Ptr;
    fn krun_vmm_run_and_exit(vm: Ptr, err: *mut Ptr) -> u64;
    fn krun_vmm_handle_destroy(handle: Ptr);
    fn krun_vmm_handle_shutdown(handle: Ptr, err: *mut Ptr) -> u64;
    fn krun_console_device_builder() -> Ptr;
    fn krun_console_builder_destroy(builder: Ptr);
    fn krun_console_builder_add_default_console(
        builder: Ptr,
        input: c_int,
        output: c_int,
        stderr: c_int,
        err: *mut Ptr,
    ) -> u64;
    fn krun_console_builder_add_inout_port(
        builder: Ptr,
        name: Bytes,
        input: c_int,
        output: c_int,
        size: *const TermSize,
        err: *mut Ptr,
    ) -> u64;
    fn krun_console_builder_build(builder: Ptr, err: *mut Ptr) -> Ptr;
    fn krun_console_device_destroy(console: Ptr);
    fn krun_balloon_device_new(err: *mut Ptr) -> Ptr;
    fn krun_balloon_device_destroy(device: Ptr);
    fn krun_balloon_device_set_free_page_reporting_mode(device: Ptr, mode: u32);
    fn krun_rng_device_new(err: *mut Ptr) -> Ptr;
    fn krun_rng_device_destroy(device: Ptr);
    fn krun_snd_device_new() -> Ptr;
    fn krun_snd_device_destroy(device: Ptr);
    fn krun_gpu_device_new(capsets: u64, err: *mut Ptr) -> Ptr;
    fn krun_gpu_device_destroy(device: Ptr);
    fn krun_gpu_device_set_display_backend(device: Ptr, backend: Ptr);
    fn krun_gpu_device_set_display_change_fd(device: Ptr, fd: c_int);
    fn krun_gpu_device_set_shm_size(device: Ptr, bytes: u64);
    fn krun_input_device_new(backend: Ptr) -> Ptr;
    fn krun_input_device_destroy(device: Ptr);
    fn krun_block_device_new(id: Bytes, path: Bytes, format: u32, err: *mut Ptr) -> Ptr;
    fn krun_block_device_destroy(device: Ptr);
    fn krun_block_device_set_read_only(device: Ptr, read_only: bool);
    fn krun_fs_device_new(tag: Bytes, path: Bytes, err: *mut Ptr) -> Ptr;
    fn krun_fs_device_new_read_only(tag: Bytes, path: Bytes, err: *mut Ptr) -> Ptr;
    fn krun_fs_device_new_null(tag: Bytes, err: *mut Ptr) -> Ptr;
    fn krun_fs_device_destroy(device: Ptr);
    fn krun_fs_device_set_permission_semantics(device: Ptr, semantics: u32, err: *mut Ptr) -> u64;
    fn krun_fs_device_set_fixed_owner(device: Ptr, uid: u32, gid: u32, err: *mut Ptr) -> u64;
    fn krun_fs_device_set_cache_timeouts(device: Ptr, lookup_ms: u32, attr_ms: u32, err: *mut Ptr) -> u64;
    fn krun_fs_device_set_cache_policy(device: Ptr, policy: u32, err: *mut Ptr) -> u64;
    fn krun_vsock_device_new(cid: u64, features: u32, err: *mut Ptr) -> Ptr;
    fn krun_vsock_device_add_unix_port(device: Ptr, port: u32, path: Bytes, listen: bool);
    fn krun_vsock_device_destroy(device: Ptr);
    fn krun_net_device_new_unixgram_fd(
        id: Bytes,
        fd: c_int,
        mac: *const u8,
        features: u32,
        flags: u32,
        err: *mut Ptr,
    ) -> Ptr;
    fn krun_net_device_new_unixgram_path(
        id: Bytes,
        path: Bytes,
        mac: *const u8,
        features: u32,
        flags: u32,
        err: *mut Ptr,
    ) -> Ptr;
    fn krun_net_device_destroy(device: Ptr);
}

struct Owned(NonNull<c_void>, Destroy);

impl Owned {
    fn new(ptr: Ptr, destroy: Destroy) -> Option<Self> {
        NonNull::new(ptr).map(|ptr| Self(ptr, destroy))
    }

    fn get(&self) -> Ptr {
        self.0.as_ptr()
    }

    /// Only for parameters documented as consuming the object, including on failure.
    fn transfer(self) -> Ptr {
        ManuallyDrop::new(self).get()
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each constructor provides the matching destructor; transfers disarm Drop.
        unsafe { (self.1)(self.get()) }
    }
}

#[repr(C)]
struct PushStrVtable {
    slots: u16,
    reserved1: u16,
    reserved2: u32,
    drop: Option<unsafe extern "C" fn(Ptr)>,
    push: unsafe extern "C" fn(Ptr, Bytes) -> bool,
}

#[repr(C)]
struct BorrowedVtable {
    tag: u32,
    metadata: u32,
    vtable: *const PushStrVtable,
    data: Ptr,
}

unsafe extern "C" fn push_error(data: Ptr, bytes: Bytes) -> bool {
    if bytes.len != 0 {
        // SAFETY: libkrun supplies these bytes for this call; data is our borrowed Vec.
        unsafe { &mut *data.cast::<Vec<u8>>() }
            .extend_from_slice(unsafe { std::slice::from_raw_parts(bytes.data, bytes.len) });
    }
    true
}

fn error(what: &str, code: u64, err: Option<Owned>) -> anyhow::Error {
    let Some(err) = err else {
        return anyhow::anyhow!("{what}: libkrun error {code:#x}");
    };
    let vtable = PushStrVtable {
        slots: 1,
        reserved1: 0,
        reserved2: 0,
        drop: None,
        push: push_error,
    };
    let mut message = Vec::<u8>::new();
    // KRUN_TEMP_OBJ: borrowed, call-scoped callback, never consumed by libkrun.
    let mut writer = BorrowedVtable {
        tag: 16777228, // KRUN_PUSH_STR_TYPE_TAG
        metadata: 0,
        vtable: &vtable,
        data: (&mut message as *mut Vec<u8>).cast(),
    };
    // SAFETY: the error is live and the writer and its storage outlive the call.
    let result = unsafe {
        krun_error_message(err.get(), (&mut writer as *mut BorrowedVtable).cast());
        krun_error_result(err.get())
    };
    anyhow::anyhow!("{what}: {} (libkrun {result:#x})", String::from_utf8_lossy(&message))
}

fn result(what: &str, call: impl FnOnce(*mut Ptr) -> u64) -> Result<()> {
    let mut err = null_mut();
    let code = call(&mut err);
    let err = Owned::new(err, krun_error_destroy);
    if code == 0 { Ok(()) } else { Err(error(what, code, err)) }
}

fn create(what: &str, destroy: Destroy, call: impl FnOnce(*mut Ptr) -> Ptr) -> Result<Owned> {
    let mut err = null_mut();
    let ptr = call(&mut err);
    let err = Owned::new(err, krun_error_destroy);
    Owned::new(ptr, destroy).ok_or_else(|| error(what, 0, err))
}

pub fn init_log(level: u32) -> Result<()> {
    // SAFETY: -1 uses libkrun's default log target; pass a valid level and an error output slot.
    result("krun_init_log", |err| unsafe { krun_init_log(-1, level, 0, 0, err) })
}

pub struct Builder {
    vmm: Owned,
    devices: Owned,
}

impl Builder {
    pub fn new(cpus: u8, ram_mib: u32, nested: bool, reset_exit_code: u8) -> Result<Self> {
        // SAFETY: both constructors return unique owned handles.
        let vmm = Owned::new(unsafe { krun_vmm_builder_new() }, krun_vmm_builder_destroy)
            .context("creating libkrun VM builder")?;
        let devices = Owned::new(
            unsafe { krun_mmio_device_manager_new() },
            krun_mmio_device_manager_destroy,
        )
        .context("creating libkrun device manager")?;
        // SAFETY: valid builder handle and error output slots.
        unsafe {
            result("krun_vmm_builder_vcpus", |err| {
                krun_vmm_builder_vcpus(vmm.get(), cpus, err)
            })?;
            result("krun_vmm_builder_ram_mib", |err| {
                krun_vmm_builder_ram_mib(vmm.get(), ram_mib, err)
            })?;
            if nested && !krun_check_nested_virt() {
                bail!("This Mac cannot run nested virtual machines. Turn off nested virtualization in Resources.");
            }
            krun_vmm_builder_nested_virt(vmm.get(), nested);
            krun_vmm_builder_reset_exit_code(vmm.get(), reset_exit_code);
            krun_vmm_builder_shutdown_support(vmm.get(), true);
        }
        Ok(Self { vmm, devices })
    }

    fn add(&mut self, device: Owned) {
        // SAFETY: the device manager takes ownership of this attachable device.
        unsafe { krun_mmio_device_manager_add(self.devices.get(), device.transfer()) }
    }

    pub fn payload(&mut self, kernel: &Path, initrd: Option<&Path>, cmdline: &str) -> Result<()> {
        // SAFETY: the strings are borrowed for this call; the setter consumes the payload.
        unsafe {
            let payload = create("krun_payload_load_external", krun_payload_destroy, |err| {
                krun_payload_load_external(
                    Bytes::path(kernel),
                    KERNEL_FORMAT_RAW,
                    initrd.map_or(Bytes::ABSENT, Bytes::path),
                    Bytes::string(cmdline),
                    err,
                )
            })?;
            krun_vmm_builder_payload(self.vmm.get(), payload.transfer());
        }
        Ok(())
    }

    pub fn disk(&mut self, id: &str, path: &Path, format: u32, read_only: bool) -> Result<()> {
        // SAFETY: v2 copies id/path and returns a new device. Cached I/O and macOS Relaxed sync
        // are the defaults, as with v1's krun_add_disk2.
        unsafe {
            let disk = create("krun_block_device_new", krun_block_device_destroy, |err| {
                krun_block_device_new(Bytes::string(id), Bytes::path(path), format, err)
            })?;
            krun_block_device_set_read_only(disk.get(), read_only);
            self.add(disk);
        }
        Ok(())
    }

    pub fn share(&mut self, tag: &str, path: &Path, read_only: bool, (uid, gid): (u32, u32)) -> Result<()> {
        // SAFETY: v2 copies tag/path; each setter borrows the device until add consumes it.
        unsafe {
            let new = if read_only {
                krun_fs_device_new_read_only
            } else {
                krun_fs_device_new
            };
            let share = create("creating virtio-fs device", krun_fs_device_destroy, |err| {
                new(Bytes::string(tag), Bytes::path(path), err)
            })?;
            let handle = share.get();
            result("setting share permissions", |err| {
                krun_fs_device_set_permission_semantics(handle, PERMISSION_SIMPLIFIED_FIXED_OWNER, err)
            })?;
            result("setting share owner", |err| {
                krun_fs_device_set_fixed_owner(handle, uid, gid, err)
            })?;
            result("setting share cache timeouts", |err| {
                krun_fs_device_set_cache_timeouts(handle, 1000, 1000, err)
            })?;
            result("setting share file cache policy", |err| {
                krun_fs_device_set_cache_policy(handle, CACHE_KEEP_UNCHANGED, err)
            })?;
            // Leave DAX unset: requesting a zero-byte window still allocates a window in v2.
            self.add(share);
        }
        Ok(())
    }

    pub fn empty_share(&mut self, tag: &str) -> Result<()> {
        // SAFETY: the constructor borrows the tag and returns an owned device.
        self.add(create(
            "creating empty share slot",
            krun_fs_device_destroy,
            |err| unsafe { krun_fs_device_new_null(Bytes::string(tag), err) },
        )?);
        Ok(())
    }

    pub fn vsock(&mut self, device: Vsock) {
        self.add(device.0);
    }

    pub fn bridge(&mut self, fd: OwnedFd, mac: [u8; 6]) -> Result<()> {
        // SAFETY: libkrun consumes fd even on failure and copies the MAC.
        self.add(create("attaching bridge", krun_net_device_destroy, |err| unsafe {
            krun_net_device_new_unixgram_fd(Bytes::string("net0"), fd.into_raw_fd(), mac.as_ptr(), 0, 0, err)
        })?);
        Ok(())
    }

    pub fn proxy(&mut self, path: &Path) -> Result<()> {
        let mac = [0x5a, 0x94, 0xef, 0xe4, 0x0c, 0xee];
        // SAFETY: libkrun copies the path and MAC and returns an owned device.
        self.add(create("attaching gvproxy", krun_net_device_destroy, |err| unsafe {
            krun_net_device_new_unixgram_path(
                Bytes::string("net0"),
                Bytes::path(path),
                mac.as_ptr(),
                COMPAT_NET_FEATURES,
                NET_FLAG_VFKIT,
                err,
            )
        })?);
        Ok(())
    }

    /// Builds the GPU before allocating its owned display callback.
    ///
    /// SAFETY: make_backend must return a live owned KrunDisplayBackend from this libkrun.
    pub unsafe fn gpu(&mut self, wake_fd: BorrowedFd<'_>, make_backend: impl FnOnce() -> Ptr) -> Result<()> {
        const VENUS: u64 = 16; // KRUN_GPU_CAPSET_VENUS
        let gpu = create("creating Venus GPU", krun_gpu_device_destroy, |err| unsafe {
            krun_gpu_device_new(VENUS, err)
        })?;
        let wake_fd = wake_fd.try_clone_to_owned().context("duplicating display wake pipe")?;
        // SAFETY: gpu is live; the setters consume the owned fd and callback.
        unsafe {
            krun_gpu_device_set_shm_size(gpu.get(), 4 << 30);
            krun_gpu_device_set_display_change_fd(gpu.get(), wake_fd.into_raw_fd());
            krun_gpu_device_set_display_backend(gpu.get(), make_backend());
        }
        self.add(gpu);
        Ok(())
    }

    /// Takes ownership of the libkrun input callback handle.
    ///
    /// SAFETY: backend must be a live owned KrunInputBackend from this libkrun.
    pub unsafe fn input(&mut self, backend: Ptr) -> Result<()> {
        // SAFETY: the caller transfers the backend; libkrun returns an owned device.
        let device = Owned::new(unsafe { krun_input_device_new(backend) }, krun_input_device_destroy)
            .context("creating virtio input device")?;
        self.add(device);
        Ok(())
    }

    pub fn sound(&mut self) -> Result<()> {
        // SAFETY: the constructor returns an owned attachable sound device.
        self.add(
            Owned::new(unsafe { krun_snd_device_new() }, krun_snd_device_destroy)
                .context("creating Core Audio device")?,
        );
        Ok(())
    }

    pub fn utilities(&mut self, reclaim: bool) -> Result<()> {
        // SAFETY: valid error output slots and newly created device handles.
        unsafe {
            let balloon = create("krun_balloon_device_new", krun_balloon_device_destroy, |err| {
                krun_balloon_device_new(err)
            })?;
            if reclaim {
                krun_balloon_device_set_free_page_reporting_mode(balloon.get(), FREE_PAGE_REPORTING_REPLACE);
            }
            self.add(balloon);
            self.add(create("krun_rng_device_new", krun_rng_device_destroy, |err| {
                krun_rng_device_new(err)
            })?);
        }
        Ok(())
    }

    fn add_console(&mut self, path: Option<&Path>) -> Result<Option<File>> {
        let file = path
            .map(File::create)
            .transpose()
            .context("opening guest console log")?;
        // SAFETY: console descriptors remain open while the VM is running; the term size
        // is copied within add_inout_port. The console builder is consumed by build.
        unsafe {
            let builder = Owned::new(krun_console_device_builder(), krun_console_builder_destroy)
                .context("creating console builder")?;
            if let Some(file) = &file {
                let mut win: libc::winsize = std::mem::zeroed();
                let _ = libc::ioctl(libc::STDIN_FILENO, libc::TIOCGWINSZ, &mut win);
                let size = TermSize {
                    cols: win.ws_col,
                    rows: win.ws_row,
                };
                result("adding hvc0 console port", |err| {
                    krun_console_builder_add_inout_port(
                        builder.get(),
                        Bytes::string("hvc0"),
                        -1,
                        file.as_raw_fd(),
                        &size,
                        err,
                    )
                })?;
            } else {
                result("adding default console", |err| {
                    krun_console_builder_add_default_console(
                        builder.get(),
                        libc::STDIN_FILENO,
                        libc::STDOUT_FILENO,
                        libc::STDERR_FILENO,
                        err,
                    )
                })?;
            }
            self.add(create(
                "krun_console_builder_build",
                krun_console_device_destroy,
                |err| krun_console_builder_build(builder.transfer(), err),
            )?);
        }
        Ok(file)
    }

    pub fn build(mut self, console: Option<&Path>) -> Result<Vm> {
        let console = self.add_console(console)?;
        // SAFETY: the builder consumes the manager and is itself consumed even on failure.
        let inner = unsafe {
            krun_vmm_builder_devices(self.vmm.get(), self.devices.transfer());
            create("krun_vmm_builder_build", krun_vmm_destroy, |err| {
                krun_vmm_builder_build(self.vmm.transfer(), err)
            })?
        };
        Ok(Vm {
            inner,
            _console: console,
        })
    }
}

pub struct Vsock(Owned);

impl Vsock {
    pub fn new(tsi: bool) -> Result<Self> {
        let flags = if tsi { TSI_HIJACK_INET } else { 0 };
        // SAFETY: a new vsock device with the same CID as v1's implicit device.
        create("creating vsock device", krun_vsock_device_destroy, |err| unsafe {
            krun_vsock_device_new(3, flags, err)
        })
        .map(Self)
    }

    pub fn port(&mut self, port: u32, path: &Path, listen: bool) -> Result<()> {
        anyhow::ensure!(!path.as_os_str().as_bytes().contains(&0), "NUL in vsock path");
        // SAFETY: libkrun copies the path into this device's configuration.
        unsafe { krun_vsock_device_add_unix_port(self.0.get(), port, Bytes::path(path), listen) };
        Ok(())
    }
}

pub struct Vm {
    inner: Owned,
    // libkrun borrows the descriptor; keep it live until the VM is destroyed.
    _console: Option<File>,
}

impl Vm {
    pub fn handle(&self) -> Result<VmHandle> {
        // SAFETY: libkrun borrows the VMM and returns a new owned controller.
        let handle = create("krun_vmm_handle", krun_vmm_handle_destroy, |err| unsafe {
            krun_vmm_handle(self.inner.get(), err)
        })?;
        Ok(VmHandle(handle))
    }

    pub fn run(self) -> Result<()> {
        // SAFETY: run_and_exit consumes the VMM, even if it returns an error.
        result("krun_vmm_run_and_exit", |err| unsafe {
            krun_vmm_run_and_exit(self.inner.transfer(), err)
        })
    }
}

pub struct VmHandle(Owned);

// SAFETY: libkrun explicitly allows moving a controller to another thread.
unsafe impl Send for VmHandle {}

impl VmHandle {
    pub fn shutdown(&self) -> Result<()> {
        // SAFETY: this handle owns a controller usable even if the VMM disconnected.
        result("krun_vmm_handle_shutdown", |err| unsafe {
            krun_vmm_handle_shutdown(self.0.get(), err)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_configuration_reports_libkrun_error() {
        let error = Builder::new(0, 1024, false, 77)
            .err()
            .expect("zero CPUs must fail")
            .to_string();
        assert!(error.starts_with("krun_vmm_builder_vcpus:"), "{error}");
        assert!(error.contains("libkrun 0x100002000000001"), "{error}");
    }

    #[test]
    fn build_without_payload_returns_error_after_taking_devices() {
        let builder = Builder::new(1, 1024, false, 100).unwrap();
        let error = builder
            .build(None)
            .err()
            .expect("missing payload must fail")
            .to_string();
        assert!(error.starts_with("krun_vmm_builder_build:"), "{error}");
        assert!(error.contains("payload"), "{error}");
    }
}
