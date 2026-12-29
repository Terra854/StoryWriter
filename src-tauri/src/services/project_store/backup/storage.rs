//! Device-local observations for backup planning. Only regular canonical directories may
//! authorize automatic writes or reviewed moves. Free-space values are advisory snapshots.
use super::{regular_metadata, BackupIndex, CHANGED, REDIRECT};
use std::{fs::File, io::Read, path::Path};

/// Untrusted inventories and receipts must not allocate memory without a byte limit.
pub(super) fn bounded_read(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let meta = regular_metadata(path)?;
    if !meta.is_file() || meta.len() > limit {
        return Err("Backup metadata is invalid or exceeds the supported size.".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|_| CHANGED)?;
    if bytes.len() as u64 > limit {
        return Err(CHANGED.into());
    }
    Ok(bytes)
}

/// Refuse low space without reclaiming an existing version. Allocation overhead and
/// concurrent writers can still make the actual write fail after this check.
pub(super) fn check_space(parent: &Path, index: &BackupIndex) -> Result<(), String> {
    let needed = index
        .files
        .values()
        .try_fold(0u64, |sum, file| sum.checked_add(file.bytes))
        .ok_or("The project is too large to copy.")?;
    require_space(needed, available(parent))
}

/// Keep the unknown-capacity case separate from an actual zero-space result.
pub(super) fn require_space(needed: u64, free: Option<u64>) -> Result<(), String> {
    if free.is_some_and(|bytes| bytes < needed) {
        return Err("Not enough space for this copy. Choose another drive or make space first. No older copies were removed.".into());
    }
    Ok(())
}

/// Compare physical identity as well as the resolved path. The last folder name and its
/// index can survive a copy to a different drive or be recreated by an unrelated writer.
pub(crate) fn directory_id(path: &Path) -> Result<String, String> {
    let meta = regular_metadata(path)?;
    if !meta.is_dir() || path.canonicalize().map_err(|_| REDIRECT)? != path {
        return Err(REDIRECT.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(format!("{}-{}", meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
        // BY_HANDLE_FILE_INFORMATION contains thirteen DWORDs with the volume serial
        // at offset seven and the high/low file index in its final two fields.
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetFileInformationByHandle(handle: *mut std::ffi::c_void, info: *mut u32) -> i32;
        }
        let file = File::options()
            .access_mode(0)
            .custom_flags(0x02000000 | 0x00200000) // directory access without following a reparse point
            .open(path)
            .map_err(|_| "Cannot identify this backup location.")?;
        let mut info = [0u32; 13];
        // SAFETY: the directory handle lives through the call and the output has the
        // exact size and DWORD alignment of BY_HANDLE_FILE_INFORMATION.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0
            || info[0] & 0x400 != 0
            || info[0] & 0x10 == 0
            || (info[11] == 0 && info[12] == 0)
        {
            return Err("Cannot verify backup folder identity on this drive.".into());
        }
        Ok(format!("{}-{}-{}", info[7], info[11], info[12]))
    }
    #[cfg(not(any(unix, windows)))]
    Err("Directory identity is unavailable on this platform.".into())
}

/// Query the capacity available to the calling account, respecting its volume quota.
#[cfg(windows)]
pub(super) fn available(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            free: *mut u64,
            total: *mut u64,
            all_free: *mut u64,
        ) -> i32;
    }
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the terminated path and output remain valid, both optional outputs are null.
    let ok = unsafe {
        GetDiskFreeSpaceExW(path.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
    };
    (ok != 0).then_some(free)
}

/// Use available blocks rather than the blocks reserved for an administrative account.
#[cfg(unix)]
pub(super) fn available(path: &Path) -> Option<u64> {
    use std::{ffi::CString, mem::MaybeUninit, os::unix::ffi::OsStrExt};
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: statvfs initializes the entire output structure on success.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return None;
    }
    let stats = unsafe { stats.assume_init() };
    (stats.f_bavail as u64).checked_mul(stats.f_frsize as u64)
}

/// The write path still handles insufficient storage if no capacity query is available.
#[cfg(not(any(unix, windows)))]
pub(super) fn available(_: &Path) -> Option<u64> {
    None
}
