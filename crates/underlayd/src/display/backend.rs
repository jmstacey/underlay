//! libkrun 2 adapter for the existing Underlay Metal display.

use super::{Display, Displays, Presents, Sink};
use crate::krun::{self, VtableHeader, krun_display_blob, krun_rect, krun_vtable_handle_new, vm::Builder};
use std::collections::HashMap;
use std::ffi::{c_int, c_void};
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::sync::Arc;
use underlay_proto::DisplayState;

const BACKEND_TAG: u32 = 16777254;
const CONTEXT_TAG: u32 = 16777255;
const ERROR_TAG: u64 = 16777253 << 32;
const MAX_SCANOUTS: usize = underlay_proto::MAX_SCANOUTS as usize;

type Handle = *mut c_void;
type ErrorOut = *mut Handle;

#[repr(C)]
#[derive(Clone, Copy)]
struct FrameBuffer {
    data: *mut u8,
    len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Bytes {
    data: *const u8,
    len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DmabufPlane {
    stride: u32,
    offset: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DmabufInfo {
    planes: [DmabufPlane; 4],
    width: u32,
    height: u32,
    fourcc: u32,
    modifier: u64,
}

#[repr(C)]
struct BackendVtable {
    header: VtableHeader,
    max_displays: unsafe extern "C" fn(Handle) -> u32,
    features: unsafe extern "C" fn(Handle) -> u64,
    create_context: unsafe extern "C" fn(Handle, ErrorOut) -> Handle,
}

#[repr(C)]
struct ContextVtable {
    header: VtableHeader,
    display_info: unsafe extern "C" fn(Handle, u32, Handle, ErrorOut) -> u64,
    configure: unsafe extern "C" fn(Handle, u32, u32, u32, u32, ErrorOut) -> u64,
    disable: unsafe extern "C" fn(Handle, u32, ErrorOut) -> u64,
    alloc_frame: unsafe extern "C" fn(Handle, u32, *mut u32, ErrorOut) -> u64,
    frame_buffer: unsafe extern "C" fn(Handle, u32, *mut FrameBuffer, ErrorOut) -> u64,
    present_frame: unsafe extern "C" fn(Handle, u32, u32, *const krun_rect, ErrorOut) -> u64,
    release_frame: unsafe extern "C" fn(Handle, u32),
    import_dmabuf: unsafe extern "C" fn(Handle, *const c_int, DmabufInfo, *mut u32, ErrorOut) -> u64,
    release_dmabuf: unsafe extern "C" fn(Handle, u32, ErrorOut) -> u64,
    configure_dmabuf: unsafe extern "C" fn(Handle, u32, u32, *const krun_rect, ErrorOut) -> u64,
    present_dmabuf: unsafe extern "C" fn(Handle, u32, *const krun_rect, ErrorOut) -> u64,
    set_cursor: unsafe extern "C" fn(Handle, u32, u32, u32, u32, u32, u32, u32, u32, Bytes, ErrorOut) -> u64,
    move_cursor: unsafe extern "C" fn(Handle, u32, u32, u32, ErrorOut) -> u64,
    present_dmabuf_pending: unsafe extern "C" fn(Handle, u32, *const krun_rect, *mut bool, ErrorOut) -> u64,
    presented_fd: unsafe extern "C" fn(Handle) -> i32,
    take_presented: unsafe extern "C" fn(Handle, *mut u32, ErrorOut) -> u64,
}

static BACKEND: BackendVtable = BackendVtable {
    header: VtableHeader::new(3, drop_backend),
    max_displays,
    features,
    create_context,
};

static CONTEXT: ContextVtable = ContextVtable {
    header: VtableHeader::new(16, drop_context),
    display_info,
    configure,
    disable,
    alloc_frame,
    frame_buffer,
    present_frame,
    release_frame,
    import_dmabuf,
    release_dmabuf,
    configure_dmabuf,
    present_dmabuf,
    set_cursor,
    move_cursor,
    present_dmabuf_pending,
    presented_fd,
    take_presented,
};

unsafe extern "C" {
    fn krun_display_info_writer_enabled(info: Handle, enabled: bool);
    fn krun_display_info_writer_size(info: Handle, width: u32, height: u32);
    fn krun_display_info_writer_refresh_rate(info: Handle, rate: u32);
    fn krun_display_info_writer_physical_size(info: Handle, width_mm: u16, height_mm: u16);
    fn krun_display_info_writer_destroy(info: Handle);
    fn krun_error_new(result: u64) -> Handle;
}

struct Backend {
    displays: &'static Displays,
    presents: Option<&'static Presents>,
    sink: Option<Arc<Sink>>,
}

struct Context {
    // Drop Metal textures before the mappings behind them.
    display: Display,
    dmabufs: HashMap<u32, Mapping>,
    next_dmabuf: u32,
    attachments: [Option<u32>; MAX_SCANOUTS],
    modes: Vec<DisplayState>,
    // The basic framebuffer path has at most one outstanding frame per scanout.
    buffers: [Option<FrameBuffer>; MAX_SCANOUTS],
}

impl Context {
    fn new(display: Display) -> Self {
        Self {
            display,
            dmabufs: HashMap::new(),
            next_dmabuf: 0,
            attachments: [None; MAX_SCANOUTS],
            modes: Vec::new(),
            buffers: [None; MAX_SCANOUTS],
        }
    }

    fn discard(&mut self, frame: u32) {
        if let Some(buf) = self.buffers.get_mut(frame as usize)
            && buf.take().is_some()
        {
            self.display.release_frame(frame);
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        for frame in 0..MAX_SCANOUTS as u32 {
            self.discard(frame);
        }
    }
}

pub fn attach(
    vm: &mut Builder,
    displays: &'static Displays,
    presents: Option<&'static Presents>,
    sink: Option<Sink>,
) -> anyhow::Result<()> {
    // SAFETY: libkrun owns the handle and drops this Box through drop_backend.
    unsafe {
        vm.gpu(displays.wake_rx.as_fd(), || {
            let data = Box::into_raw(Box::new(Backend {
                displays,
                presents,
                sink: sink.map(Arc::new),
            }));
            krun_vtable_handle_new(BACKEND_TAG, (&raw const BACKEND).cast(), data.cast())
        })
    }
}

unsafe extern "C" fn drop_backend(data: Handle) {
    // SAFETY: the handle owns the unique Box from attach.
    drop(unsafe { Box::from_raw(data.cast::<Backend>()) });
}

unsafe extern "C" fn drop_context(data: Handle) {
    // SAFETY: the handle owns the unique Box created on the GPU worker.
    objc2::rc::autoreleasepool(|_| drop(unsafe { Box::from_raw(data.cast::<Context>()) }));
}

unsafe extern "C" fn max_displays(data: Handle) -> u32 {
    // SAFETY: this callback borrows the Backend owned by its handle.
    unsafe { &*data.cast::<Backend>() }
        .displays
        .states
        .lock()
        .unwrap()
        .len() as u32
}

unsafe extern "C" fn features(data: Handle) -> u64 {
    // SAFETY: this callback borrows the Backend owned by its handle.
    let presents = unsafe { &*data.cast::<Backend>() }.presents.is_some();
    krun::DISPLAY_FEATURE_BASIC_FRAMEBUFFER
        | krun::DISPLAY_FEATURE_DMABUF_FRAMEBUFFER
        | krun::DISPLAY_FEATURE_CURSOR
        | if presents { krun::DISPLAY_FEATURE_PRESENT_FENCE } else { 0 }
}

unsafe extern "C" fn create_context(data: Handle, err: ErrorOut) -> Handle {
    // SAFETY: the backend is alive throughout the callback.
    let b = unsafe { &*data.cast::<Backend>() };
    objc2::rc::autoreleasepool(|_| match Display::new(b.displays, b.presents, b.sink.clone()) {
        Ok(display) => {
            let data = Box::into_raw(Box::new(Context::new(display)));
            // SAFETY: the static vtable describes the owned data and libkrun will release it.
            unsafe { krun_vtable_handle_new(CONTEXT_TAG, (&raw const CONTEXT).cast(), data.cast()) }
        }
        Err(e) => {
            log::error!("creating GPU display context: {e:#}");
            // SAFETY: libkrun supplied the output and takes the fieldless error.
            unsafe { *err = krun_error_new(ERROR_TAG | 1) };
            std::ptr::null_mut()
        }
    })
}

unsafe fn context<'a>(data: Handle) -> &'a mut Context {
    // SAFETY: libkrun drives a context from one thread and stops before dropping it.
    unsafe { &mut *data.cast::<Context>() }
}

fn status(result: Result<(), i32>) -> u64 {
    // Display's error numbers match the fieldless libkrun 2 codes with the sign reversed.
    result
        .err()
        .map_or(0, |code| ERROR_TAG | u64::from(code.unsigned_abs()))
}

unsafe extern "C" fn display_info(data: Handle, id: u32, writer: Handle, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    // libkrun queries from scanout zero in order. Read all ports under one lock.
    if id == 0 {
        c.modes.clear();
        c.modes
            .extend(c.display.displays.states.lock().unwrap().iter().map(|p| p.mode));
    }
    let mode = c.modes.get(id as usize);
    // SAFETY: writer is valid for this call and must be destroyed even for an invalid id.
    unsafe {
        if let Some(m) = mode {
            krun_display_info_writer_enabled(writer, m.enabled);
            krun_display_info_writer_size(writer, m.width, m.height);
            krun_display_info_writer_refresh_rate(writer, m.refresh_hz);
            if m.width_mm > 0 && m.height_mm > 0 {
                krun_display_info_writer_physical_size(writer, m.width_mm, m.height_mm);
            }
        }
        krun_display_info_writer_destroy(writer);
    }
    status(mode.map(|_| ()).ok_or(krun::DISPLAY_ERR_INVALID_SCANOUT_ID))
}

unsafe extern "C" fn configure(data: Handle, id: u32, w: u32, h: u32, format: u32, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    c.discard(id);
    objc2::rc::autoreleasepool(|_| {
        status(c.display.configure(id, w, h, format).map(|()| {
            if let Some(slot) = c.attachments.get_mut(id as usize) {
                *slot = None;
            }
        }))
    })
}

unsafe extern "C" fn disable(data: Handle, id: u32, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    c.discard(id);
    if let Some(slot) = c.attachments.get_mut(id as usize) {
        *slot = None;
    }
    status(c.display.disable(id))
}

unsafe extern "C" fn alloc_frame(data: Handle, id: u32, out: *mut u32, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    let Some(slot) = c.buffers.get_mut(id as usize) else {
        return status(Err(krun::DISPLAY_ERR_INVALID_SCANOUT_ID));
    };
    if slot.is_some() {
        return status(Err(krun::DISPLAY_ERR_OUT_OF_BUFFERS));
    }
    status(c.display.alloc_frame(id).map(|(data, len)| {
        *slot = Some(FrameBuffer { data, len });
        // SAFETY: libkrun provides the frame identifier output.
        unsafe { *out = id };
    }))
}

unsafe extern "C" fn frame_buffer(data: Handle, frame: u32, out: *mut FrameBuffer, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    let Some(Some(buf)) = c.buffers.get(frame as usize) else {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    };
    // SAFETY: libkrun supplies an out pointer and borrows the pixels only until its next callback.
    unsafe { *out = *buf };
    0
}

unsafe extern "C" fn present_frame(data: Handle, id: u32, frame: u32, _: *const krun_rect, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    if id != frame {
        c.discard(frame);
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    }
    if c.buffers.get_mut(frame as usize).and_then(Option::take).is_none() {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    }
    status(c.display.present_frame(id))
}

unsafe extern "C" fn release_frame(data: Handle, frame: u32) {
    unsafe { context(data) }.discard(frame);
}

struct Mapping(krun_display_blob);

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the import owns this mapping; the Metal texture was dropped first.
        unsafe { libc::munmap(self.0.host_ptr, self.0.size as usize) };
    }
}

impl Mapping {
    fn import(id: u32, fd: OwnedFd, layout: DmabufInfo) -> Result<Self, i32> {
        use std::os::fd::AsRawFd;

        const AR24: u32 = u32::from_le_bytes(*b"AR24");
        const XR24: u32 = u32::from_le_bytes(*b"XR24");
        const AB24: u32 = u32::from_le_bytes(*b"AB24");
        const XB24: u32 = u32::from_le_bytes(*b"XB24");
        let format = match layout.fourcc {
            AR24 => krun::DISPLAY_FORMAT_B8G8R8A8_UNORM,
            XR24 => krun::DISPLAY_FORMAT_B8G8R8X8_UNORM,
            AB24 => krun::DISPLAY_FORMAT_R8G8B8A8_UNORM,
            XB24 => krun::DISPLAY_FORMAT_R8G8B8X8_UNORM,
            _ => return Err(krun::DISPLAY_ERR_INVALID_PARAM),
        };
        if layout.modifier != 0 {
            return Err(krun::DISPLAY_ERR_INVALID_PARAM);
        }
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: fd is owned; fstat writes stat on success.
        if unsafe { libc::fstat(fd.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
            return Err(krun::DISPLAY_ERR_INVALID_PARAM);
        }
        let size = unsafe { stat.assume_init() }.st_size;
        let size = usize::try_from(size)
            .ok()
            .filter(|&n| n > 0)
            .ok_or(krun::DISPLAY_ERR_INVALID_PARAM)?;
        let DmabufPlane { stride, offset } = layout.planes[0];
        // SAFETY: map the existing shared storage, which remains mapped after fd closes.
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            log::warn!("mapping display import: {}", std::io::Error::last_os_error());
            return Err(krun::DISPLAY_ERR_INTERNAL);
        }
        Ok(Self(krun_display_blob {
            resource_id: id,
            format,
            width: layout.width,
            height: layout.height,
            stride,
            offset,
            host_ptr: ptr,
            size: size as u64,
        }))
    }
}

unsafe extern "C" fn import_dmabuf(
    data: Handle,
    fds: *const c_int,
    layout: DmabufInfo,
    out: *mut u32,
    _: ErrorOut,
) -> u64 {
    // SAFETY: libkrun hands over exactly four owned fd slots, with -1 for empty slots.
    let [fd, rest @ ..] =
        unsafe { *fds.cast::<[c_int; 4]>() }.map(|fd| (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) }));
    let Some(fd) = fd.filter(|_| rest.iter().all(Option::is_none)) else {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    };
    let c = unsafe { context(data) };
    status(objc2::rc::autoreleasepool(|_| {
        let id = c.next_dmabuf;
        c.next_dmabuf = id.checked_add(1).ok_or(krun::DISPLAY_ERR_OUT_OF_BUFFERS)?;
        let mapping = Mapping::import(id, fd, layout)?;
        c.display.blob_texture(&mapping.0)?;
        c.dmabufs.insert(id, mapping);
        // SAFETY: libkrun supplies an output pointer for the import ID.
        unsafe { *out = id };
        Ok(())
    }))
}

unsafe extern "C" fn release_dmabuf(data: Handle, id: u32, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    for slot in &mut c.attachments {
        if *slot == Some(id) {
            *slot = None;
        }
    }
    c.display.blobs.remove(&id);
    status(c.dmabufs.remove(&id).map(|_| ()).ok_or(krun::DISPLAY_ERR_INVALID_PARAM))
}

unsafe extern "C" fn configure_dmabuf(data: Handle, scanout: u32, id: u32, src: *const krun_rect, _: ErrorOut) -> u64 {
    if !src.is_null() || scanout as usize >= MAX_SCANOUTS {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    }
    let c = unsafe { context(data) };
    c.discard(scanout);
    let Some(mapping) = c.dmabufs.get(&id) else {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    };
    let b = mapping.0;
    status(objc2::rc::autoreleasepool(|_| {
        c.display.configure(scanout, b.width, b.height, b.format)?;
        c.attachments[scanout as usize] = Some(id);
        Ok(())
    }))
}

unsafe extern "C" fn present_dmabuf(data: Handle, scanout: u32, damage: *const krun_rect, _: ErrorOut) -> u64 {
    let c = unsafe { context(data) };
    let Some(mapping) = c
        .attachments
        .get(scanout as usize)
        .and_then(|id| c.dmabufs.get(&(*id)?))
    else {
        return status(Err(krun::DISPLAY_ERR_INVALID_SCANOUT_ID));
    };
    let b = mapping.0;
    // SAFETY: libkrun keeps the optional damage rectangle valid for this call.
    let damage = unsafe { damage.as_ref() };
    status(objc2::rc::autoreleasepool(|_| {
        c.display.present_blob(scanout, &b, damage).map(|_| ())
    }))
}

unsafe extern "C" fn present_dmabuf_pending(
    data: Handle,
    scanout: u32,
    damage: *const krun_rect,
    out: *mut bool,
    _: ErrorOut,
) -> u64 {
    let c = unsafe { context(data) };
    let Some(mapping) = c
        .attachments
        .get(scanout as usize)
        .and_then(|id| c.dmabufs.get(&(*id)?))
    else {
        return status(Err(krun::DISPLAY_ERR_INVALID_SCANOUT_ID));
    };
    let b = mapping.0;
    // SAFETY: libkrun keeps the optional damage rectangle valid for this call.
    let damage = unsafe { damage.as_ref() };
    match objc2::rc::autoreleasepool(|_| c.display.present_blob(scanout, &b, damage)) {
        Ok(pending) => {
            // SAFETY: libkrun provides the output boolean.
            unsafe { *out = pending };
            0
        }
        Err(code) => status(Err(code)),
    }
}

unsafe extern "C" fn presented_fd(data: Handle) -> i32 {
    unsafe { context(data) }.display.presents.map_or(-1, |p| p.fd())
}

unsafe extern "C" fn take_presented(data: Handle, out: *mut u32, _: ErrorOut) -> u64 {
    let mask = unsafe { context(data) }.display.presents.map_or(0, |p| p.take());
    // SAFETY: libkrun provides the output mask.
    unsafe { *out = mask };
    0
}

unsafe extern "C" fn set_cursor(
    data: Handle,
    scanout: u32,
    width: u32,
    height: u32,
    format: u32,
    hot_x: u32,
    hot_y: u32,
    x: u32,
    y: u32,
    pixels: Bytes,
    _: ErrorOut,
) -> u64 {
    let c = unsafe { context(data) };
    if width == 0 || height == 0 {
        return status(c.display.set_cursor(scanout, None));
    }
    let Some(len) = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
    else {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    };
    if pixels.len != len || pixels.data.is_null() {
        return status(Err(krun::DISPLAY_ERR_INVALID_PARAM));
    }
    let cursor = krun::krun_display_cursor {
        width,
        height,
        format,
        hot_x,
        hot_y,
        x,
        y,
        reserved: 0,
        pixels: pixels.data,
    };
    status(c.display.set_cursor(scanout, Some(&cursor)))
}

unsafe extern "C" fn move_cursor(data: Handle, scanout: u32, x: u32, y: u32, _: ErrorOut) -> u64 {
    unsafe { context(data) }.display.move_cursor(scanout, x, y);
    0
}

#[test]
#[ignore = "requires Metal and IOSurface"]
fn cursor_callbacks_validate_pixels_and_hide() {
    let displays = Box::leak(Box::new(Displays::new(Vec::new()).unwrap()));
    let mut c = Context::new(Display::new(displays, None, None).unwrap());
    let data = (&raw mut c).cast();
    let err = std::ptr::null_mut();
    let pixels = [0x11223344u32; 16];
    let bytes = Bytes {
        data: pixels.as_ptr().cast(),
        len: 64,
    };
    // SAFETY: call with the live context and a configured scanout.
    unsafe {
        assert_eq!(configure(data, 0, 64, 64, krun::DISPLAY_FORMAT_B8G8R8X8_UNORM, err), 0);
        assert_eq!(
            set_cursor(
                data,
                0,
                4,
                4,
                krun::DISPLAY_FORMAT_B8G8R8A8_UNORM,
                1,
                2,
                30,
                40,
                bytes,
                err,
            ),
            0
        );
        assert_eq!(
            set_cursor(
                data,
                0,
                3,
                4,
                krun::DISPLAY_FORMAT_B8G8R8A8_UNORM,
                1,
                2,
                30,
                40,
                bytes,
                err,
            ),
            ERROR_TAG | 4
        );
        assert_eq!(
            set_cursor(
                data,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                Bytes {
                    data: std::ptr::null(),
                    len: 0,
                },
                err,
            ),
            0
        );
        assert_eq!(move_cursor(data, 0, 10, 20, err), 0);
    }
}

#[test]
#[ignore = "requires Metal and IOSurface"]
fn shared_import_presents_to_two_scanouts_and_releases() {
    use std::os::fd::IntoRawFd;
    use std::os::unix::fs::FileExt;

    objc2::rc::autoreleasepool(|_| {
        let path = std::env::temp_dir().join(format!("underlay-test-blob-{}", std::process::id()));
        let file = std::fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        std::fs::remove_file(path).unwrap();
        file.set_len(16384).unwrap();
        let color = 0xff123456u32;
        file.write_all_at(&color.to_ne_bytes(), 512 + 256).unwrap();
        let fds = [file.into_raw_fd(), -1, -1, -1];
        let displays = Box::leak(Box::new(Displays::new(Vec::new()).unwrap()));
        let mut c = Context::new(Display::new(displays, None, None).unwrap());
        let data = (&raw mut c).cast();
        let err = std::ptr::null_mut();
        let mut planes = [DmabufPlane { stride: 0, offset: 0 }; 4];
        planes[0] = DmabufPlane {
            stride: 512,
            offset: 256,
        };
        let layout = DmabufInfo {
            planes,
            width: 64,
            height: 8,
            fourcc: u32::from_le_bytes(*b"XR24"),
            modifier: 0,
        };
        let mut imported = u32::MAX;
        // SAFETY: as in the C ABI, transfer the fds and run serial callbacks on the live context.
        unsafe {
            assert_eq!(import_dmabuf(data, fds.as_ptr(), layout, &mut imported, err), 0);
            for id in [0, 1] {
                assert_eq!(configure_dmabuf(data, id, imported, std::ptr::null(), err), 0);
                assert_eq!(present_dmabuf(data, id, std::ptr::null(), err), 0);
                assert_eq!(super::pixel(&mut c.display, id, 1), color);
            }
            let mut pending = true;
            assert_eq!(present_dmabuf_pending(data, 0, std::ptr::null(), &mut pending, err), 0);
            assert!(!pending);
            assert_eq!(presented_fd(data), -1);
            let mut mask = u32::MAX;
            assert_eq!(take_presented(data, &mut mask, err), 0);
            assert_eq!(mask, 0);
            assert_eq!(disable(data, 0, err), 0);
            assert_eq!(present_dmabuf(data, 1, std::ptr::null(), err), 0);
            assert_eq!(disable(data, 1, err), 0);
            assert_eq!(release_dmabuf(data, imported, err), 0);
            assert_eq!(release_dmabuf(data, imported, err), ERROR_TAG | 4);
            assert!(c.dmabufs.is_empty() && c.display.blobs.is_empty());
        }
    });
}

#[test]
#[ignore = "requires Metal and IOSurface"]
fn basic_frame_ids_can_be_abandoned_and_reused() {
    objc2::rc::autoreleasepool(|_| {
        let displays = Box::leak(Box::new(Displays::new(Vec::new()).unwrap()));
        let display = Display::new(displays, None, None).unwrap();
        let mut context = Context::new(display);
        let data = (&raw mut context).cast();
        let err = std::ptr::null_mut();
        let mut id = u32::MAX;
        let mut buf = FrameBuffer {
            data: std::ptr::null_mut(),
            len: 0,
        };
        // SAFETY: equivalent to serial libkrun calls with this live context and output slots.
        unsafe {
            for width in [64, 65] {
                assert_eq!(
                    configure(data, 0, width, 2, krun::DISPLAY_FORMAT_B8G8R8X8_UNORM, err),
                    0
                );
                assert_eq!(alloc_frame(data, 0, &mut id, err), 0);
                assert_eq!(alloc_frame(data, 0, &mut id, err), ERROR_TAG | 5);
                assert_eq!(frame_buffer(data, id, &mut buf, err), 0);
                assert!(!buf.data.is_null());
                assert_eq!(buf.len, width as usize * 2 * 4);
                release_frame(data, id);
                assert_eq!(frame_buffer(data, id, &mut buf, err), ERROR_TAG | 4);
                assert_eq!(alloc_frame(data, 0, &mut id, err), 0);
                assert_eq!(frame_buffer(data, id, &mut buf, err), 0);
                buf.data.write_bytes(0, buf.len);
                assert_eq!(present_frame(data, 0, id, std::ptr::null(), err), 0);
            }
        }
    });
}
