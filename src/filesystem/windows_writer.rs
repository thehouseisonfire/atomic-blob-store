use std::fs::File;
use std::io::{self, Write};
use std::os::windows::io::FromRawHandle;
use std::path::{Path, PathBuf};

use atomic_write_file_xplat::{AtomicWriteFile, CommitPhase, OpenOptions};
use windows_sys::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CREATE_NEW, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_WRITE_THROUGH,
    MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};

use super::{AtomicBlobStoreError, StoreConfig, StoreOperation, delete_file, move_file, wide_path};

pub(super) enum WindowsSaveWriter {
    Shared(AtomicWriteFile),
    Native(NativeStaging),
}

impl WindowsSaveWriter {
    pub(super) fn open(
        destination: &Path,
        name: &str,
        retain_on_sync_error: bool,
    ) -> io::Result<Self> {
        let mut options = OpenOptions::new();
        options.retain_staging_on_sync_error(retain_on_sync_error);
        match options.open_with_staging_name(destination, name) {
            Ok(writer) => Ok(Self::Shared(writer)),
            // In the pinned writer, these validation errors precede exclusive creation.
            // The native path preserves compatibility with paths outside its profile.
            Err(error)
                if error.kind() == io::ErrorKind::InvalidInput
                    && error.raw_os_error().is_none() =>
            {
                NativeStaging::open(destination.with_file_name(name), retain_on_sync_error)
                    .map(Self::Native)
            }
            Err(error) => Err(error),
        }
    }

    pub(super) fn keep_staging(self) {
        match self {
            Self::Shared(writer) => {
                writer.keep_staging();
            }
            Self::Native(mut staging) => staging.retain = true,
        }
    }

    pub(super) fn commit(
        self,
        _config: &StoreConfig,
        destination: &Path,
    ) -> Result<(), AtomicBlobStoreError> {
        match self {
            Self::Shared(writer) => {
                #[cfg(test)]
                if let Some(commit) = &_config.windows_commit {
                    return commit(writer)
                        .map_err(|source| AtomicBlobStoreError::AtomicCommit { source });
                }

                writer.commit_detailed().map_err(|error| {
                    let phase = error.phase();
                    let source = error.into_io_error();
                    match phase {
                        CommitPhase::PrepareStaging | CommitPhase::SyncStaging => {
                            envelope_write_error(source)
                        }
                        _ => AtomicBlobStoreError::AtomicCommit { source },
                    }
                })
            }
            Self::Native(staging) => staging.commit(destination),
        }
    }
}

impl Write for WindowsSaveWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::Shared(writer) => writer.write(bytes),
            Self::Native(staging) => staging.file_mut().write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Shared(writer) => writer.flush(),
            Self::Native(staging) => staging.file_mut().flush(),
        }
    }
}

fn envelope_write_error(source: io::Error) -> AtomicBlobStoreError {
    AtomicBlobStoreError::Io {
        operation: StoreOperation::WriteEnvelope,
        source,
    }
}

pub(super) struct NativeStaging {
    file: Option<File>,
    path: PathBuf,
    retain: bool,
}

impl NativeStaging {
    fn open(path: PathBuf, retain: bool) -> io::Result<Self> {
        let wide = wide_path(&path);
        // SAFETY: the path is NUL-terminated and staging inherits the directory ACL.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_WRITE,
                0,
                std::ptr::null(),
                CREATE_NEW,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_WRITE_THROUGH,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: successful exclusive creation returned an owned handle.
        let file = unsafe { File::from_raw_handle(handle) };
        Ok(Self {
            file: Some(file),
            path,
            retain,
        })
    }

    fn file_mut(&mut self) -> &mut File {
        self.file.as_mut().expect("staging file is open")
    }

    fn commit(mut self, destination: &Path) -> Result<(), AtomicBlobStoreError> {
        self.file_mut().sync_all().map_err(envelope_write_error)?;
        self.file.take();
        // Once publication has been attempted the staging name may have been consumed.
        self.retain = true;
        let result = match move_file(&self.path, destination, MOVEFILE_WRITE_THROUGH) {
            Err(error)
                if matches!(
                    error.raw_os_error().map(|code| code as u32),
                    Some(ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS)
                ) =>
            {
                move_file(
                    &self.path,
                    destination,
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )
            }
            result => result,
        };
        result.map_err(|source| AtomicBlobStoreError::AtomicCommit { source })
    }
}

impl Drop for NativeStaging {
    fn drop(&mut self) {
        self.file.take();
        if !self.retain {
            let _ = delete_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximum_suffix_uses_shared_writer_with_exclusive_staging() {
        let root = tempfile::tempdir().unwrap();
        let leaf = format!(
            "{}.{}",
            "a".repeat(64),
            "b".repeat(crate::MAX_FILENAME_SUFFIX_LEN - 1)
        );
        let destination = root.path().join(&leaf);
        let name = format!("{leaf}.tmp-v1.save.{}", "c".repeat(64));
        let staging = root.path().join(&name);

        std::fs::write(&staging, b"previous owner").unwrap();
        assert!(matches!(
            WindowsSaveWriter::open(&destination, &name, false),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists
        ));
        assert_eq!(std::fs::read(&staging).unwrap(), b"previous owner");
        std::fs::remove_file(&staging).unwrap();

        let writer = WindowsSaveWriter::open(&destination, &name, false).unwrap();
        assert!(matches!(writer, WindowsSaveWriter::Shared(_)));
        drop(writer);
        assert!(!staging.exists());
    }
}
