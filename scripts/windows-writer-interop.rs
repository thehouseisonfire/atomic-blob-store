use atomic_blob_store::{
    AtomicBlobStoreOptions, BlobFormatIdentity, BlockingAtomicBlobStore, ENVELOPE_VERSION_V1,
};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().expect("prepare or verify");
    let root = PathBuf::from(args.next().expect("root"));
    fs::create_dir_all(&root)?;
    let format = BlobFormatIdentity::new(b"INTEROP!", ".blob", ENVELOPE_VERSION_V1)?;
    let store =
        BlockingAtomicBlobStore::open(&root, "interop", AtomicBlobStoreOptions::new(format))?;
    if mode == "prepare" {
        store.save(b"key", b"payload".to_vec())?;
        let namespace = root.join("interop");
        let canonical = fs::read_dir(&namespace)?
            .next()
            .ok_or(io::Error::other("missing canonical file"))??
            .path();
        let leaf = canonical
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap();
        let stale = namespace.join(format!("{leaf}.tmp-v1.save.{}", "a".repeat(64)));
        fs::copy(&canonical, &stale)?;
        fs::OpenOptions::new().write(true).open(stale)?.set_times(
            fs::FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(7200)),
        )?;
        fs::copy(
            &canonical,
            namespace.join(format!("{leaf}.tmp-v1.save.{}", "b".repeat(64))),
        )?;
        fs::write(namespace.join("unrelated.tmp"), b"unrelated")?;
    } else {
        assert_eq!(mode, "verify");
        assert_eq!(store.load(b"key")?.as_deref(), Some(b"payload".as_slice()));
        let report = store.cleanup_stale_temporary_files(Duration::from_secs(3600))?;
        assert_eq!(report.removed.len(), 1);
        assert_eq!(report.skipped.len(), 1);
        assert!(root.join("interop/unrelated.tmp").exists());
    }
    store.close()?;
    Ok(())
}
