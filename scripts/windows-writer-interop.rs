use atomic_blob_store::{
    AtomicBlobStoreOptions, BlobFormatIdentity, BlockingAtomicBlobStore, ENVELOPE_VERSION_V1,
    blob_filename,
};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().expect("prepare or verify");
    let root = PathBuf::from(args.next().expect("root"));
    fs::create_dir_all(&root)?;
    let format = BlobFormatIdentity::new(b"INTEROP!", ".blob", ENVELOPE_VERSION_V1)?;
    let name = blob_filename(&format, b"key");
    let store =
        BlockingAtomicBlobStore::open(&root, "interop", AtomicBlobStoreOptions::new(format))?;
    let namespace = root.join("interop");
    let canonical = namespace.join(&name);
    let stale = namespace.join(format!("{name}.tmp-v1.save.{}", "a".repeat(64)));
    let recent = namespace.join(format!("{name}.tmp-v1.save.{}", "b".repeat(64)));
    let unrelated = namespace.join("unrelated.tmp");
    if mode == "prepare" {
        store.save(b"key", b"payload".to_vec())?;
        fs::copy(&canonical, &stale)?;
        fs::OpenOptions::new().write(true).open(stale)?.set_times(
            fs::FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(7200)),
        )?;
        fs::copy(&canonical, &recent)?;
        fs::write(&unrelated, b"unrelated")?;
    } else {
        assert_eq!(mode, "verify");
        assert_eq!(store.load(b"key")?.as_deref(), Some(b"payload".as_slice()));
        let report = store.cleanup_stale_temporary_files(Duration::from_secs(3600))?;
        assert_eq!(report.removed.len(), 1);
        assert_eq!(report.skipped.len(), 1);
        assert!(!stale.try_exists()?);
        assert!(recent.try_exists()?);
        assert_eq!(fs::read(&unrelated)?, b"unrelated");
    }
    store.close()?;
    Ok(())
}
