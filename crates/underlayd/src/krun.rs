//! VM assembly and device callback types for the pinned libkrun.

#![allow(non_camel_case_types)]

use std::ffi::c_void;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub mod vm;

pub type Handle = *mut c_void;
pub type ErrorOut = *mut Handle;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytes {
    pub(crate) data: *const u8,
    pub(crate) len: usize,
}

impl Bytes {
    pub fn new(bytes: &[u8]) -> Self {
        Self {
            data: bytes.as_ptr(),
            len: bytes.len(),
        }
    }

    pub fn string(s: &str) -> Self {
        Self::new(s.as_bytes())
    }

    pub fn path(path: &Path) -> Self {
        Self::new(path.as_os_str().as_bytes())
    }

    pub const ABSENT: Self = Self {
        data: std::ptr::null(),
        len: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesMut {
    pub(crate) data: *mut u8,
    pub(crate) len: usize,
}

impl BytesMut {
    // SAFETY: the owning callback must not let the slice outlive its call.
    pub unsafe fn as_slice(&mut self) -> &mut [u8] {
        if self.len == 0 || self.data.is_null() {
            return &mut [];
        }
        // SAFETY: libkrun provides initialized writable storage.
        unsafe { std::slice::from_raw_parts_mut(self.data, self.len) }
    }
}

pub const KRUN_DISK_FORMAT_RAW: u32 = 0;
pub const KRUN_DISK_FORMAT_QCOW2: u32 = 1;

pub const DISPLAY_FEATURE_BASIC_FRAMEBUFFER: u64 = 1;
pub const DISPLAY_FEATURE_DMABUF_FRAMEBUFFER: u64 = 2;
pub const DISPLAY_FEATURE_PRESENT_FENCE: u64 = 8;
pub const DISPLAY_FEATURE_CURSOR: u64 = 16;

pub const DISPLAY_ERR_INTERNAL: i32 = -1;
pub const DISPLAY_ERR_INVALID_SCANOUT_ID: i32 = -3;
pub const DISPLAY_ERR_INVALID_PARAM: i32 = -4;
pub const DISPLAY_ERR_OUT_OF_BUFFERS: i32 = -5;

pub const DISPLAY_FORMAT_B8G8R8A8_UNORM: u32 = 1;
pub const DISPLAY_FORMAT_B8G8R8X8_UNORM: u32 = 2;
pub const DISPLAY_FORMAT_R8G8B8A8_UNORM: u32 = 67;
pub const DISPLAY_FORMAT_R8G8B8X8_UNORM: u32 = 134;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct krun_rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct krun_display_cursor {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub hot_x: u32,
    pub hot_y: u32,
    pub x: u32,
    pub y: u32,
    pub reserved: u32,
    pub pixels: *const u8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct krun_display_blob {
    pub resource_id: u32,
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub offset: u32,
    pub host_ptr: *mut c_void,
    pub size: u64,
}

/// Common header of libkrun 2 callback vtables (KRUN_VTABLE).
#[repr(C)]
pub struct VtableHeader {
    slots: u16,
    reserved1: u16,
    reserved2: u32,
    drop: Option<unsafe extern "C" fn(*mut c_void)>,
}

impl VtableHeader {
    pub const fn new(slots: u16, drop: unsafe extern "C" fn(*mut c_void)) -> Self {
        Self {
            slots,
            reserved1: 0,
            reserved2: 0,
            drop: Some(drop),
        }
    }
}

const _: () = assert!(std::mem::size_of::<VtableHeader>() == 2 * std::mem::size_of::<usize>());

unsafe extern "C" {
    pub fn krun_vtable_handle_new(tag: u32, vtable: *const c_void, data: *const c_void) -> *mut c_void;
}
