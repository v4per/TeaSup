//! Protected directory for recovery state. Only SYSTEM and administrators have access.
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{LocalFree, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows::Win32::Security::{
    DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES,
};
use windows::Win32::Storage::FileSystem::CreateDirectoryW;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;

const SDDL: &str = "O:SYD:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)";
const READ_CONTROL: u32 = 0x0002_0000;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const REPARSE_POINT: u32 = 0x400;

/// Keeps the directory open without FILE_SHARE_DELETE so it cannot be renamed
/// during journal access. Its parent is the OS system directory.
pub struct SecureRecoveryDir {
    path: PathBuf,
    _directory: File,
    _parent: File,
    created: bool,
}

fn wide(path: &std::ffi::OsStr) -> Vec<u16> {
    path.encode_wide().chain(std::iter::once(0)).collect()
}

fn win_error(context: &str, error: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("{context}: {error}"))
}

unsafe fn descriptor_string(descriptor: PSECURITY_DESCRIPTOR) -> io::Result<String> {
    let mut output = PWSTR::null();
    ConvertSecurityDescriptorToStringSecurityDescriptorW(
        descriptor,
        SDDL_REVISION_1,
        OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
        &mut output,
        None,
    )
    .map_err(|error| win_error("security descriptor conversion", error))?;
    let text = output
        .to_string()
        .map_err(|error| win_error("security descriptor text", error));
    let _ = LocalFree(Some(HLOCAL(output.0.cast())));
    text
}

impl SecureRecoveryDir {
    /// Exclusively own the network recovery lifecycle across service and stand.
    pub fn lock_lifecycle(&self) -> io::Result<File> {
        lock_lifecycle_at(&self.path)
    }
    pub fn open_or_create() -> io::Result<Self> {
        Self::open_system(true)
    }
    pub fn open_existing() -> io::Result<Self> {
        Self::open_system(false)
    }
    fn open_system(create: bool) -> io::Result<Self> {
        let mut buffer = vec![0u16; 32768];
        let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
        if len == 0 || len >= buffer.len() {
            return Err(io::Error::other("cannot determine Windows system directory"));
        }
        let parent = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len]));
        let path = parent.join("TeaSupNetworkRecovery");
        Self::open_path(&path, create)
    }

    fn open_path(path: &Path, allow_create: bool) -> io::Result<Self> {
        unsafe {
            let parent = path
                .parent()
                .ok_or_else(|| io::Error::other("recovery directory has no parent"))?;
            let parent_handle = OpenOptions::new()
                .read(true)
                .access_mode(READ_CONTROL)
                .share_mode(3)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(parent)?;
            let parent_metadata = parent_handle.metadata()?;
            if !parent_metadata.is_dir() || parent_metadata.file_attributes() & REPARSE_POINT != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "recovery parent is a reparse point",
                ));
            }
            let mut expected = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(wide(std::ffi::OsStr::new(SDDL)).as_ptr()),
                SDDL_REVISION_1,
                &mut expected,
                None,
            )
            .map_err(|error| win_error("recovery ACL", error))?;
            let attrs = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: expected.0,
                bInheritHandle: false.into(),
            };
            let create = if allow_create {
                Some(CreateDirectoryW(
                    PCWSTR(wide(path.as_os_str()).as_ptr()),
                    Some(&attrs),
                ))
            } else {
                None
            };
            let created = create.as_ref().is_some_and(|result| result.is_ok());
            if let Some(Err(error)) = create {
                if error.code().0 as u32 != 0x8007_00b7 {
                    let _ = LocalFree(Some(HLOCAL(expected.0)));
                    return Err(win_error("create recovery directory", error));
                }
            }
            let expected_text = descriptor_string(expected);
            let _ = LocalFree(Some(HLOCAL(expected.0)));
            let expected_text = expected_text?;
            let directory = OpenOptions::new()
                .read(true)
                .access_mode(READ_CONTROL)
                .share_mode(3)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(path)?;
            let metadata = directory.metadata()?;
            if !metadata.is_dir() || metadata.file_attributes() & REPARSE_POINT != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "recovery directory is a reparse point",
                ));
            }
            let mut actual = PSECURITY_DESCRIPTOR::default();
            let status = GetSecurityInfo(
                HANDLE(directory.as_raw_handle()),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                None,
                None,
                None,
                None,
                Some(&mut actual),
            );
            if status.0 != 0 {
                return Err(win_error("read recovery ACL", status.0));
            }
            let actual_text = descriptor_string(actual);
            let _ = LocalFree(Some(HLOCAL(actual.0)));
            if actual_text? != expected_text {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "recovery directory ACL or owner differs",
                ));
            }
            Ok(Self {
                path: path.to_owned(),
                _directory: directory,
                _parent: parent_handle,
                created,
            })
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn created(&self) -> bool {
        self.created
    }
}

fn lock_lifecycle_at(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .open(path.join("lifecycle.lock"))
}

use std::os::windows::ffi::OsStringExt;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_untrusted_directory_is_rejected() {
        let path = std::env::temp_dir().join(format!("teasup-acl-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        assert!(SecureRecoveryDir::open_path(&path, false).is_err());
        std::fs::remove_dir(path).unwrap();
    }

    #[test]
    fn lifecycle_lock_excludes_other_owner_until_released() {
        let path = std::env::temp_dir().join(format!("teasup-lock-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        let lock = lock_lifecycle_at(&path).unwrap();
        assert!(lock_lifecycle_at(&path).is_err());
        drop(lock);
        drop(lock_lifecycle_at(&path).unwrap());
        std::fs::remove_file(path.join("lifecycle.lock")).unwrap();
        std::fs::remove_dir(path).unwrap();
    }
}
