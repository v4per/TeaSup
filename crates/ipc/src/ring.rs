//! Shared-memory ring buffer for bulk media frames.

use std::sync::Arc;

use teasup_common::{Error, Result};

const SLOT_ALIGN: usize = 4096;

/// A single-slot shared-memory buffer backed by a Windows file mapping.
pub struct SharedRing {
    name: String,
    capacity: usize,
    #[cfg(windows)]
    map: windows::Win32::Foundation::HANDLE,
    #[cfg(windows)]
    ptr: *mut u8,
    #[cfg(windows)]
    owner: bool,
}

// The mapping is process-shared; all access is externally synchronized by the caller.
unsafe impl Send for SharedRing {}
unsafe impl Sync for SharedRing {}

impl SharedRing {
    /// Create (owner) or open (non-owner) a named mapping of `capacity` bytes.
    pub fn open(name: &str, capacity: usize, create: bool) -> Result<Self> {
        let capacity = capacity.div_ceil(SLOT_ALIGN) * SLOT_ALIGN;
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use windows::Win32::Foundation::HANDLE;
            use windows::Win32::System::Memory::{
                CreateFileMappingW, MapViewOfFile, FILE_MAP_ALL_ACCESS, PAGE_READWRITE,
            };
            let wide: Vec<u16> = std::ffi::OsStr::new(name)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let handle: HANDLE = unsafe {
                CreateFileMappingW(
                    HANDLE(std::ptr::null_mut()),
                    None,
                    PAGE_READWRITE,
                    (capacity >> 32) as u32,
                    (capacity & 0xffff_ffff) as u32,
                    windows::core::PCWSTR(wide.as_ptr()),
                )
            }
            .map_err(|e| Error::Ipc(format!("CreateFileMappingW: {e}")))?;
            let view = unsafe { MapViewOfFile(handle, FILE_MAP_ALL_ACCESS, 0, 0, capacity) };
            if view.Value.is_null() {
                return Err(Error::Ipc("MapViewOfFile returned null".into()));
            }
            Ok(Self {
                name: name.to_string(),
                capacity,
                map: handle,
                ptr: view.Value as *mut u8,
                owner: create,
            })
        }
        #[cfg(not(windows))]
        {
            let _ = (name, capacity, create);
            Err(Error::Ipc("shared memory is Windows-only".into()))
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Copy `data` to the start of the mapping.
    pub fn write(&self, data: &[u8]) -> Result<()> {
        if data.len() > self.capacity {
            return Err(Error::Ipc("ring write exceeds capacity".into()));
        }
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), self.ptr, data.len());
        }
        Ok(())
    }

    /// Copy `len` bytes from the start of the mapping.
    pub fn read(&self, len: usize) -> Result<Vec<u8>> {
        if len > self.capacity {
            return Err(Error::Ipc("ring read exceeds capacity".into()));
        }
        let mut out = vec![0u8; len];
        unsafe {
            std::ptr::copy_nonoverlapping(self.ptr, out.as_mut_ptr(), len);
        }
        Ok(out)
    }
}

impl Drop for SharedRing {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            use windows::Win32::Foundation::CloseHandle;
            use windows::Win32::System::Memory::{UnmapViewOfFile, MEMORY_MAPPED_VIEW_ADDRESS};
            unsafe {
                let _ = UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                    Value: self.ptr as *mut core::ffi::c_void,
                });
                if self.owner {
                    let _ = CloseHandle(self.map);
                }
            }
        }
    }
}

/// Convenience constructor returning `Arc<SharedRing>`.
pub fn new_ring(name: &str, capacity: usize, create: bool) -> Result<Arc<SharedRing>> {
    Ok(Arc::new(SharedRing::open(name, capacity, create)?))
}
