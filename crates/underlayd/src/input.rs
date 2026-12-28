//! Input devices the guest sees as virtio-input, fed by the app over the
//! control socket with evdev events already translated from macOS.

use crate::krun::{VtableHeader, krun_vtable_handle_new, vm::Builder};
use anyhow::Result;
use std::collections::VecDeque;
use std::ffi::{CStr, c_int, c_void};
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::Mutex;
use underlay_proto::{ABS_MAX, Device, Event, TOUCH_SLOTS};

const EV_KEY: u8 = 0x01;
const EV_REL: u8 = 0x02;
const EV_ABS: u8 = 0x03;
const EV_MSC: u8 = 0x04;
const MSC_SCAN: u16 = 0x04;

const KEY_MAX: u16 = 0x2ff;
const BTN_MISC: u16 = 0x100;
const KEY_OK: u16 = 0x160;
const BTN_TRIGGER_HAPPY: u16 = 0x2c0;
const BTN_TRIGGER_HAPPY40: u16 = 0x2e7;
const BTN_LEFT: u16 = 0x110;
const BTN_MIDDLE: u16 = 0x112;
const BTN_EXTRA: u16 = 0x114;
const BTN_TOOL_FINGER: u16 = 0x145;
const BTN_TOUCH: u16 = 0x14a;
const BTN_TOOL_DOUBLETAP: u16 = 0x14d;
const BTN_TOOL_TRIPLETAP: u16 = 0x14e;
const BTN_TOOL_QUADTAP: u16 = 0x14f;
const BTN_TOOL_QUINTTAP: u16 = 0x148;
const REL_X: u16 = 0x00;
const REL_Y: u16 = 0x01;
const REL_HWHEEL: u16 = 0x06;
const REL_WHEEL: u16 = 0x08;
const REL_WHEEL_HI_RES: u16 = 0x0b;
const REL_HWHEEL_HI_RES: u16 = 0x0c;
const ABS_X: u8 = 0x00;
const ABS_Y: u8 = 0x01;
const ABS_MT_SLOT: u8 = 0x2f;
const ABS_MT_TOUCH_MAJOR: u8 = 0x30;
const ABS_MT_TOUCH_MINOR: u8 = 0x31;
const ABS_MT_POSITION_X: u8 = 0x35;
const ABS_MT_POSITION_Y: u8 = 0x36;
const ABS_MT_TRACKING_ID: u8 = 0x39;
const INPUT_PROP_POINTER: u16 = 0x00;
const INPUT_PROP_BUTTONPAD: u16 = 0x02;

/// The touchpad's units: hundredths of a millimetre.
const TOUCHPAD_RES: u32 = 100;

/// One absolute axis: range and resolution (units per millimetre).
#[derive(Clone, Copy)]
struct Axis {
    min: i32,
    max: i32,
    res: u32,
}

/// Events queued beyond this are dropped: the guest is not reading.
const QUEUE_MAX: usize = 8192;

pub struct InputDevice {
    device: Device,
    /// The touchpad's surface, in its units.
    size: (i32, i32),
    queue: Mutex<VecDeque<Event>>,
    // libkrun polls the read end; a byte on it means "events queued".
    ready_rx: OwnedFd,
    ready_tx: OwnedFd,
}

impl InputDevice {
    fn new(device: Device, size: (i32, i32)) -> Result<InputDevice> {
        let mut fds = [0; 2];
        // SAFETY: `fds` has room for the two descriptors pipe() writes.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        // SAFETY: pipe() gave us these two descriptors to own.
        let (ready_rx, ready_tx) = unsafe {
            use std::os::fd::FromRawFd;
            (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1]))
        };
        for fd in [&ready_rx, &ready_tx] {
            // SAFETY: plain fcntl on descriptors we just created.
            let fd = fd.as_raw_fd();
            if unsafe { libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) } == -1
                || unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } == -1
            {
                return Err(std::io::Error::last_os_error().into());
            }
        }
        Ok(InputDevice {
            device,
            size,
            queue: Mutex::new(VecDeque::new()),
            ready_rx,
            ready_tx,
        })
    }

    /// Queues a batch of events for the guest and wakes libkrun.
    pub fn push(&self, events: &[Event]) {
        if events.is_empty() {
            return;
        }
        let mut q = self.queue.lock().unwrap();
        if events.len() > QUEUE_MAX - q.len() {
            log::warn!(
                "{:?}: guest is not reading input; dropping {} events",
                self.device,
                events.len()
            );
            return;
        }
        let wake = q.is_empty();
        q.extend(events.iter().copied());
        if wake {
            // SAFETY: a one-byte write to our own nonblocking pipe; old wakeups
            // were drained while holding the same queue lock.
            while unsafe { libc::write(self.ready_tx.as_raw_fd(), [1u8].as_ptr().cast(), 1) } == -1
                && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
            {}
        }
    }

    fn name(&self) -> &'static CStr {
        match self.device {
            Device::Keyboard => c"Underlay Keyboard",
            Device::Pointer(_) => c"Underlay Trackpad Follows the Mac",
            Device::Touchpad => c"Underlay Trackpad",
            Device::Mouse => c"Underlay Mouse",
            Device::MouseMac => c"Underlay Mouse Follows the Mac",
        }
    }

    fn axis(&self, axis: u8) -> Option<Axis> {
        let (w, h) = self.size;
        let mm = |max| Axis {
            min: 0,
            max,
            res: TOUCHPAD_RES,
        };
        match (self.device, axis) {
            (Device::Pointer(_), ABS_X | ABS_Y) => Some(Axis {
                min: 0,
                max: ABS_MAX,
                res: 0,
            }),
            (Device::Touchpad, ABS_X | ABS_MT_POSITION_X) => Some(mm(w)),
            (Device::Touchpad, ABS_Y | ABS_MT_POSITION_Y) => Some(mm(h)),
            // A contact's size, in the same units: libinput tells a palm or
            // a thumb from a finger by it.
            (Device::Touchpad, ABS_MT_TOUCH_MAJOR | ABS_MT_TOUCH_MINOR) => Some(mm(w.max(h))),
            (Device::Touchpad, ABS_MT_SLOT) => Some(Axis {
                min: 0,
                max: TOUCH_SLOTS - 1,
                res: 0,
            }),
            (Device::Touchpad, ABS_MT_TRACKING_ID) => Some(Axis {
                min: 0,
                max: 0xffff,
                res: 0,
            }),
            _ => None,
        }
    }

    fn properties(&self, bits: &mut [u8]) {
        if self.device == Device::Touchpad {
            for p in [INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD] {
                if let Some(b) = bits.get_mut(p as usize / 8) {
                    *b |= 1 << (p % 8);
                }
            }
        }
    }

    fn capabilities(&self, kind: u8, bits: &mut [u8]) {
        let mut set = |bit: u16| {
            if let Some(b) = bits.get_mut(bit as usize / 8) {
                *b |= 1 << (bit % 8);
            }
        };
        match (self.device, kind) {
            (Device::Keyboard, EV_KEY) => {
                // Every key, but no buttons: a button would make the guest
                // take the keyboard for a pointer or a joystick.
                (1..BTN_MISC)
                    .chain(KEY_OK..BTN_TRIGGER_HAPPY)
                    .chain(BTN_TRIGGER_HAPPY40 + 1..=KEY_MAX)
                    .for_each(&mut set);
            }
            // Exactly three buttons: the kernel's joystick driver takes an
            // absolute pointer with any others for a joystick.
            (Device::Pointer(_), EV_KEY) => (BTN_LEFT..=BTN_MIDDLE).for_each(&mut set),
            (Device::Pointer(_) | Device::Mouse | Device::MouseMac, EV_REL) => {
                [REL_HWHEEL, REL_WHEEL, REL_WHEEL_HI_RES, REL_HWHEEL_HI_RES]
                    .into_iter()
                    .for_each(&mut set);
                if matches!(self.device, Device::Mouse | Device::MouseMac) {
                    [REL_X, REL_Y].into_iter().for_each(&mut set);
                }
            }
            (Device::Pointer(_), EV_ABS) => [ABS_X, ABS_Y].into_iter().for_each(|a| set(a as u16)),
            // Never sent, but an absolute mouse with wheels is told from a
            // joystick by having EV_MSC as well (joydev_dev_is_absolute_mouse).
            (Device::Pointer(_), EV_MSC) => set(MSC_SCAN),
            (Device::Mouse | Device::MouseMac, EV_KEY) => (BTN_LEFT..=BTN_EXTRA).for_each(&mut set),
            (Device::Touchpad, EV_KEY) => [
                BTN_LEFT,
                BTN_TOUCH,
                BTN_TOOL_FINGER,
                BTN_TOOL_DOUBLETAP,
                BTN_TOOL_TRIPLETAP,
                BTN_TOOL_QUADTAP,
                BTN_TOOL_QUINTTAP,
            ]
            .into_iter()
            .for_each(&mut set),
            (Device::Touchpad, EV_ABS) => [
                ABS_X,
                ABS_Y,
                ABS_MT_SLOT,
                ABS_MT_POSITION_X,
                ABS_MT_POSITION_Y,
                ABS_MT_TOUCH_MAJOR,
                ABS_MT_TOUCH_MINOR,
                ABS_MT_TRACKING_ID,
            ]
            .into_iter()
            .for_each(|a| set(a as u16)),
            _ => {}
        }
    }
}

/// The devices, in [`Device`] order. Lives for the whole process.
pub struct Inputs {
    devices: Vec<InputDevice>,
}

impl Inputs {
    pub fn get(&self, device: Device) -> Option<&InputDevice> {
        let device = match device {
            // The guest desktop maps absolute pointer coordinates across its
            // full logical layout, regardless of which scanout originated
            // the event. One device is enough for every output.
            Device::Pointer(_) => Device::Pointer(0),
            device => device,
        };
        self.devices.iter().find(|d| d.device == device)
    }
}

fn devices(touchpad: Option<(i32, i32)>) -> Result<Vec<InputDevice>> {
    let size = touchpad.unwrap_or((0, 0));
    std::iter::once(Device::Keyboard)
        .chain([Device::Pointer(0), Device::Mouse, Device::MouseMac])
        .chain(touchpad.map(|_| Device::Touchpad))
        .map(|d| InputDevice::new(d, size))
        .collect()
}

// Input callback types from libkrun 2's libkrun.h.
type Handle = *mut c_void;
type ErrorOut = *mut Handle;
const BACKEND_TAG: u32 = 16777246;
const EVENT_SOURCE_TAG: u32 = 16777247;
const INVALID_PARAM: u64 = (16777245_u64 << 32) | 3; // KRUN_ERROR_INPUT_BACKEND_INVALID_PARAM

#[repr(C)]
struct BytesMut {
    data: *mut u8,
    len: usize,
}

impl BytesMut {
    // SAFETY: the owning callback must not let the slice outlive its call.
    unsafe fn as_slice(&mut self) -> &mut [u8] {
        if self.len == 0 {
            return &mut [];
        }
        // SAFETY: libkrun provides initialized writable storage.
        unsafe { std::slice::from_raw_parts_mut(self.data, self.len) }
    }
}

#[repr(C)]
struct InputEvent {
    kind: u16,
    code: u16,
    value: i32,
}

#[repr(C)]
struct DeviceIds {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
struct AbsInfo {
    min: i32,
    max: i32,
    fuzz: i32,
    flat: i32,
    res: i32,
}

#[repr(C)]
struct BackendVtable {
    header: VtableHeader,
    device_name: unsafe extern "C" fn(Handle, BytesMut, *mut u8, ErrorOut) -> u64,
    serial_number: unsafe extern "C" fn(Handle, BytesMut, *mut u8, ErrorOut) -> u64,
    device_ids: unsafe extern "C" fn(Handle, *mut DeviceIds, ErrorOut) -> u64,
    event_capabilities: unsafe extern "C" fn(Handle, u8, BytesMut, *mut u8, ErrorOut) -> u64,
    abs_info: unsafe extern "C" fn(Handle, u8, *mut AbsInfo, ErrorOut) -> u64,
    properties: unsafe extern "C" fn(Handle, BytesMut, *mut u8, ErrorOut) -> u64,
    create_event_source: unsafe extern "C" fn(Handle, ErrorOut) -> Handle,
}

#[repr(C)]
struct EventSourceVtable {
    header: VtableHeader,
    notification_event: unsafe extern "C" fn(Handle, ErrorOut) -> Handle,
    next_event: unsafe extern "C" fn(Handle, *mut bool, *mut InputEvent, ErrorOut) -> u64,
}

static BACKEND: BackendVtable = BackendVtable {
    header: VtableHeader::new(7, drop_callback),
    device_name,
    serial_number,
    device_ids,
    event_capabilities,
    abs_info,
    properties,
    create_event_source,
};

static EVENT_SOURCE: EventSourceVtable = EventSourceVtable {
    header: VtableHeader::new(2, drop_callback),
    notification_event,
    next_event,
};

unsafe extern "C" {
    fn krun_event_rx_from_fd(fd: c_int, read_size: usize, flags: u64) -> Handle;
}

// The handles own only the callback, never the process-lifetime device.
unsafe extern "C" fn drop_callback(_: Handle) {}

unsafe fn dev<'a>(instance: Handle) -> &'a InputDevice {
    // SAFETY: the device outlives the callback that borrows it.
    unsafe { &*instance.cast::<InputDevice>() }
}

unsafe extern "C" fn device_name(instance: Handle, mut buf: BytesMut, out: *mut u8, _: ErrorOut) -> u64 {
    // SAFETY: libkrun vouches for the buffer and output pointer.
    let dst = unsafe { buf.as_slice() };
    let name = unsafe { dev(instance) }.name().to_bytes();
    let len = name.len().min(dst.len());
    dst[..len].copy_from_slice(&name[..len]);
    unsafe { *out = len as u8 };
    0
}

unsafe extern "C" fn serial_number(_: Handle, _: BytesMut, out: *mut u8, _: ErrorOut) -> u64 {
    // SAFETY: libkrun supplies a valid byte-count pointer.
    unsafe { *out = 0 };
    0
}

unsafe extern "C" fn device_ids(instance: Handle, ids: *mut DeviceIds, _: ErrorOut) -> u64 {
    let d = unsafe { dev(instance) };
    // SAFETY: libkrun supplies a valid output pointer.
    unsafe {
        *ids = DeviceIds {
            bustype: 0x06,
            vendor: 0x1af4,
            product: 0x0100 + d.device.to_u8() as u16,
            version: 1,
        };
    }
    0
}

fn bitmap_len(bits: &[u8]) -> u8 {
    bits.iter().rposition(|&b| b != 0).map_or(0, |i| (i + 1) as u8)
}

unsafe extern "C" fn event_capabilities(
    instance: Handle,
    kind: u8,
    mut buf: BytesMut,
    out: *mut u8,
    _: ErrorOut,
) -> u64 {
    // SAFETY: libkrun vouches for the bitmap and byte-count pointer.
    let bits = unsafe { buf.as_slice() };
    bits.fill(0);
    unsafe { dev(instance) }.capabilities(kind, bits);
    unsafe { *out = bitmap_len(bits) };
    0
}

unsafe extern "C" fn abs_info(instance: Handle, axis: u8, info: *mut AbsInfo, _: ErrorOut) -> u64 {
    let Some(a) = unsafe { dev(instance) }.axis(axis) else {
        return INVALID_PARAM;
    };
    // SAFETY: libkrun supplies a valid output pointer.
    unsafe {
        *info = AbsInfo {
            min: a.min,
            max: a.max,
            fuzz: 0,
            flat: 0,
            res: a.res as i32,
        }
    };
    0
}

unsafe extern "C" fn properties(instance: Handle, mut buf: BytesMut, out: *mut u8, _: ErrorOut) -> u64 {
    // SAFETY: libkrun vouches for the bitmap and byte-count pointer.
    let bits = unsafe { buf.as_slice() };
    bits.fill(0);
    unsafe { dev(instance) }.properties(bits);
    unsafe { *out = bitmap_len(bits) };
    0
}

unsafe extern "C" fn create_event_source(instance: Handle, _: ErrorOut) -> Handle {
    // SAFETY: the vtable and device data both live until the process exits.
    unsafe { krun_vtable_handle_new(EVENT_SOURCE_TAG, (&raw const EVENT_SOURCE).cast(), instance) }
}

unsafe extern "C" fn notification_event(instance: Handle, _: ErrorOut) -> Handle {
    // SAFETY: this readiness-only fd remains open for the event source's lifetime.
    unsafe { krun_event_rx_from_fd(dev(instance).ready_rx.as_raw_fd(), 0, 0) }
}

unsafe extern "C" fn next_event(instance: Handle, some: *mut bool, out: *mut InputEvent, _: ErrorOut) -> u64 {
    let d = unsafe { dev(instance) };
    let mut q = d.queue.lock().unwrap();
    let event = q.pop_front();
    if q.is_empty() {
        // Drain wakeups under the queue lock, so none is lost when a producer adds a batch.
        let mut buf = [0u8; 64];
        // SAFETY: reads into a local buffer from our own non-blocking pipe.
        while unsafe { libc::read(d.ready_rx.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) } > 0 {}
    }
    // SAFETY: libkrun provides result pointers, and reads the event only when present.
    unsafe {
        *some = event.is_some();
        if let Some(e) = event {
            *out = InputEvent {
                kind: e.kind,
                code: e.code,
                value: e.value,
            };
        }
    }
    0
}

/// Register the keyboard, whole-desktop pointer, mouse, and optional touchpad.
pub fn attach(vm: &mut Builder, touchpad: Option<(i32, i32)>) -> Result<&'static Inputs> {
    let inputs: &'static Inputs = Box::leak(Box::new(Inputs {
        devices: devices(touchpad)?,
    }));
    for d in &inputs.devices {
        // SAFETY: both vtable and device data outlive the owned callback handle.
        unsafe {
            let backend = krun_vtable_handle_new(
                BACKEND_TAG,
                (&raw const BACKEND).cast(),
                (d as *const InputDevice).cast(),
            );
            vm.input(backend)?;
        }
    }
    Ok(inputs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bit(bits: &[u8], n: u16) -> bool {
        bits[n as usize / 8] & (1 << (n % 8)) != 0
    }

    #[test]
    fn keyboard_has_keys_but_no_buttons() {
        let d = InputDevice::new(Device::Keyboard, (0, 0)).unwrap();
        let mut bits = [0u8; 96];
        d.capabilities(EV_KEY, &mut bits);
        assert!(bit(&bits, 30)); // KEY_A
        assert!(bit(&bits, 464)); // KEY_FN
        assert!(!bit(&bits, BTN_LEFT));
        assert!(!bit(&bits, BTN_TRIGGER_HAPPY));
        assert!(!bit(&bits, 0));
    }

    #[test]
    fn one_absolute_pointer_serves_every_scanout() {
        let devices = devices(None).unwrap();
        assert_eq!(
            devices
                .iter()
                .filter(|d| matches!(d.device, Device::Pointer(_)))
                .count(),
            1
        );
        let inputs = Inputs { devices };
        let pointer = &inputs.devices[1];
        assert_eq!(pointer.device, Device::Pointer(0));
        for scanout in 0..underlay_proto::MAX_SCANOUTS {
            assert!(std::ptr::eq(inputs.get(Device::Pointer(scanout)).unwrap(), pointer));
        }
    }

    #[test]
    fn pointer_is_not_a_joystick() {
        let d = InputDevice::new(Device::Pointer(0), (0, 0)).unwrap();
        let mut bits = [0u8; 96];
        d.capabilities(EV_KEY, &mut bits);
        let keys: Vec<u16> = (0..768).filter(|&k| bit(&bits, k)).collect();
        assert_eq!(keys, [BTN_LEFT, BTN_LEFT + 1, BTN_MIDDLE]);
        let mut msc = [0u8; 96];
        d.capabilities(EV_MSC, &mut msc);
        assert!(bit(&msc, MSC_SCAN));
    }

    #[test]
    fn touchpad_is_a_buttonpad_in_hundredths_of_a_millimetre() {
        let d = InputDevice::new(Device::Touchpad, (12480, 7680)).unwrap();
        let mut bits = [0u8; 96];
        d.properties(&mut bits);
        assert!(bit(&bits, INPUT_PROP_POINTER) && bit(&bits, INPUT_PROP_BUTTONPAD));
        let x = d.axis(ABS_MT_POSITION_X).unwrap();
        assert_eq!((x.max, x.res), (12480, 100));
        assert_eq!(d.axis(ABS_MT_SLOT).unwrap().max, TOUCH_SLOTS - 1);
        let major = d.axis(ABS_MT_TOUCH_MAJOR).unwrap();
        assert_eq!((major.max, major.res), (12480, 100));
        let mut keys = [0u8; 96];
        d.capabilities(EV_KEY, &mut keys);
        assert!(bit(&keys, BTN_TOOL_QUINTTAP) && bit(&keys, BTN_LEFT) && !bit(&keys, BTN_LEFT + 1));
    }

    #[test]
    fn mac_mouse_is_a_relative_mouse() {
        let d = InputDevice::new(Device::MouseMac, (0, 0)).unwrap();
        assert_eq!(d.name().to_str().unwrap(), "Underlay Mouse Follows the Mac");
        let mut rel = [0u8; 96];
        d.capabilities(EV_REL, &mut rel);
        assert!(bit(&rel, REL_X) && bit(&rel, REL_Y));
        assert!(bit(&rel, REL_WHEEL) && bit(&rel, REL_HWHEEL_HI_RES));
        let mut keys = [0u8; 96];
        d.capabilities(EV_KEY, &mut keys);
        assert!(bit(&keys, BTN_LEFT) && bit(&keys, BTN_EXTRA) && !bit(&keys, BTN_TOUCH));
    }

    #[test]
    fn events_queue_and_drain() {
        let d = InputDevice::new(Device::Pointer(0), (0, 0)).unwrap();
        d.push(&[
            Event {
                kind: 3,
                code: 0,
                value: 5,
            },
            Event {
                kind: 0,
                code: 0,
                value: 0,
            },
        ]);
        unsafe extern "C" {
            fn krun_input_event_source_next_event(
                handle: Handle,
                some: *mut bool,
                out: *mut InputEvent,
                err: ErrorOut,
            ) -> u64;
            fn krun_input_event_source_destroy(handle: Handle);
        }

        let p = (&d as *const InputDevice).cast_mut().cast();
        let mut err = std::ptr::null_mut();
        // SAFETY: destroy the owned callback before d goes out of scope.
        let source = unsafe { create_event_source(p, &mut err) };
        let mut read = || {
            let mut some = false;
            let mut e = InputEvent {
                kind: 9,
                code: 9,
                value: 9,
            };
            assert_eq!(
                unsafe { krun_input_event_source_next_event(source, &mut some, &mut e, &mut err) },
                0
            );
            assert!(err.is_null());
            some.then_some((e.kind, e.code, e.value))
        };
        assert_eq!(read(), Some((3, 0, 5)));
        assert_eq!(read(), Some((0, 0, 0)));
        let mut fd = libc::pollfd {
            fd: d.ready_rx.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 0) }, 0);
        assert_eq!(read(), None);
        d.push(&[Event {
            kind: 2,
            code: 0,
            value: -7,
        }]);
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 0) }, 1);
        assert_eq!(read(), Some((2, 0, -7)));
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 0) }, 0);
        unsafe { krun_input_event_source_destroy(source) };
    }
}
