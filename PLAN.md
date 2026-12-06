# Product plan for `atomic-write-file-xplat`

## Who should use it

Provide a synchronous Rust writer for replacing one file in a trusted directory.
A caller can stream a configuration snapshot, generated index, or checkpoint
through `std::io::Write`, finish validating it, and explicitly publish it. On
failure, the caller can distinguish a write that never reached publication, an
uncertain publication, and a published file whose directory sync failed. The
Windows backend comes with a native NTFS contract and reproducible evidence.

The useful combination is **streaming, a documented sync sequence, and
actionable recovery across platforms**. Custom staging names help applications
that already own a recovery protocol. They are an advanced option, not a
requirement for ordinary callers.

| Existing option | When it fits | What the proposed crate must add |
| --- | --- | --- |
| [`atomic-write-file` 0.3.1](https://docs.rs/atomic-write-file/0.3.1/atomic_write_file/) | An upstream-compatible writer, particularly when the existing Unix backend already meets the application's needs | A qualified Windows backend and structured publication and sync failures |
| [`tempfile::NamedTempFile`](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html) | An application wants to own the sync and recovery sequence and use an existing persistence primitive | A complete default sequence, a consistent publication outcome, and explicit recovery guidance |
| [`atomicwrites`](https://docs.rs/atomicwrites/latest/atomicwrites/) | A callback-based writer with a choice of overwrite policies is a good fit | A writer the caller can hold across streaming validation, with outcome and staging information that drive recovery |

Treat the name and standalone fork as working choices. Prototype the contract
and offer upstream the generally useful improvements if there is a viable
integration path. Reuse an existing crate if it can provide equivalent
semantics and evidence with less maintenance. Publish independently only after
an independent consumer demonstrates value and a maintainer accepts ownership.
Keep the store's current backend if neither route meets those conditions.

## Scope of the first release

- Replace or create one ordinary file with a single publication operation
  within its filesystem. Stream data without buffering the whole file.
- Provide explicit commit and discard, best-effort cleanup when a live writer
  is dropped, and an advanced option for a caller-owned sibling staging name.
- Qualify the Unix behavior on native Linux and macOS and the Windows behavior
  on local fixed NTFS. Report the tested OS and filesystem combinations. If
  upstream WASI support is retained, report its build and runtime coverage
  separately and limit its claims to that evidence. Cross-compilation checks
  availability only.
- Keep a Tokio-free default dependency graph and choose the backend by target.
  Applications can run the synchronous writer on their existing workers.
- Defer create-only publication, metadata merging, automatic retries, async
  facades, recovery-directory scanning, and support claims for remote or
  unqualified filesystems. Transactions, locking, compare-and-swap, and hostile
  directory protection are outside this contract.

## API and recovery

Start with a small surface. These are proposed names to validate with consumers.

The ordinary path should be short enough for a downstream crate to use
directly. For example, a checkpoint writer can stream bounded input into
staging, then verify its length before publishing. Returning early drops the
writer.

```rust
use atomic_write_file_xplat::AtomicWriteFile;
use std::{io, path::Path};

fn save_checkpoint(path: &Path, source: impl io::Read, size: u64) -> io::Result<()> {
    let limit = size
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "checkpoint too large"))?;
    let mut staged = AtomicWriteFile::open(path)?;
    let mut bounded = io::Read::take(source, limit);
    if io::copy(&mut bounded, &mut staged)? != size {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "checkpoint size mismatch",
        ));
    }
    staged.commit()
}
```

The caller supplies a size within its application limits and validates any
content-specific invariants before commit.

| Operation | Expected behavior |
| --- | --- |
| `AtomicWriteFile::open(path)` / `OpenOptions::open(path)` | Open staging for an ordinary single-file update. The destination retains its previous state. |
| `Write` | Write directly to staging. The caller must finish any outer buffering and check its errors before commit. `Write::flush` alone neither publishes nor gives the commit durability contract. |
| `commit(self) -> io::Result<()>` | Complete the platform sync and publication sequence. Return the original I/O error on failure, including its kind and any raw OS code. Callers using this method should inspect the destination before retrying. |
| `commit_detailed(self) -> Result<(), CommitError>` | Expose the failure phase, publication outcome, original I/O error, and a staging path when a name was assigned and may still exist. |
| `discard(self) -> io::Result<()>` | Release the writer and attempt removal of its staging entry. Report observable cleanup failures. |
| `OpenOptions::open_with_staging_name(path, component)` | Advanced naming override. Exclusively create a validated, distinct sibling or report the error. Only a collision from the create operation returns `AlreadyExists` for caller retry. |

A detailed error should expose borrowed accessors and a consuming conversion
back to the original `io::Error`. Implement `Display` and `Error::source`.
Wrapping it in a newly constructed `io::Error` loses the outer
`raw_os_error()`, so applications wanting both views should use the detailed
method. Design the public error types to permit adding phases later.

| Publication outcome | Meaning at the failure boundary | Caller response |
| --- | --- | --- |
| `NotPublished` | Known to have failed before publication, such as a staging sync failure | Retry from the input or inspect owned staging. Never assume the staging bytes are complete. |
| `Unknown` | Publication was attempted and this failure cannot establish its result | Reopen the destination under application coordination before deciding whether to try again. Retain any remaining staging for inspection. |
| `Published` | Publication succeeded and a subsequent step failed, such as Unix parent-directory sync | The new file was installed. Handle the sync failure as a persistence problem and inspect current state if needed. |

The outcome describes this call, not the state after an independent writer
acts. Record phases at actual backend boundaries, including preparation of
named staging, staging sync, publication, and parent sync. Return
`NotPublished` after a failed publication call only when the backend and
operating environment establish that result. An OS error name or a pre-call
check is insufficient evidence.

### Staging ownership and metadata

Acquire cleanup ownership only after exclusive creation succeeds. On ordinary
Drop or explicit discard, close the owned file and remove only its staging
entry. A deliberate keep operation or policy may be needed for consumers with
an existing recovery protocol. Prototype the smallest such API with the blob
store and the independent consumer before stabilizing it. It must explicitly
relinquish automatic cleanup without implying publication or persistence.
After an ambiguous commit failure, suppress automatic cleanup and report the
attempted staging path if one was assigned. A diagnostic path is neither a
proof of existence nor a capability to safely delete a later occupant. Ship
examples that coordinate with writers before inspecting or removing abandoned
entries. A cleanup error must not replace the primary write or commit failure.

Treat replacement as installing a new file object. State the creation
permissions and inherited metadata for each backend. Reuse Unix mode and
ownership controls where needed, and test effective creation mode and umask.
The store must be able to request mode `0o600` with destination mode and owner
preservation disabled. For security-sensitive files, users need a staging
directory with appropriate permissions or ACLs from the start.

Audit upstream's public file access, handle cloning, directories, seek,
custom flags, and convenience traits before deciding which to expose. Keep
source compatibility on the upstream contribution route. On an independent
route, start with the operations consumers need and document intentional
differences. In particular, a raw or cloned writable handle can bypass
finalization, and on Windows a live clone can also prevent rename. Avoid making
these escape hatches part of the core portable API.

## Backend implementation and review

1. **Audit and prototype.** Record the exact source revision, licensing,
   inherited tests, dependency graph and MSRV. For reused code, retain its
   required license, attribution, and applicable history and notices. If
   forking upstream, identify the baseline and keep reviewable upstream
   history. Demonstrate the ordinary caller path and recovery matrix before
   committing to a public fork.
2. **Preserve proven Unix machinery.** Retain directory-relative operations
   and the file-sync, rename, parent-sync sequence. Upstream 0.3.1 already
   syncs the parent after rename. Preserve that phase and report its failure
   as `Published`. If keeping the Linux unnamed path, track the staging name
   from the moment it is linked, including on failure of the subsequent sync.
   Keep the upstream post-link sync for that path. An explicit name needs
   named exclusive creation from the start. Report no path for an unnamed
   file that never acquired a name. [Upstream Unix implementation](https://docs.rs/crate/atomic-write-file/0.3.1/source/src/imp/unix/mod.rs)
3. **Start Windows from the qualified store sequence.** Keep exclusive
   creation, per-write write-through, final staging flush, handle release,
   and the current create-then-replace call sequence as the first baseline.
   Consider single-call replacement or removing per-write write-through only
   as separately measured and qualified changes. Implement the pathname and
   ownership requirements in [the Windows contract](CONTRACT.md). Prefer
   standard library operations where their behavior satisfies the contract,
   and keep any required unsafe calls behind a narrow target-specific backend.
4. **Test at the syscall boundary.** Provide a private deterministic seam in
   the writer's own tests. Keep production dispatch static. Inject failures
   before publication, at publication with and without a simulated move, and
   after successful publication. Store tests inject the corresponding
   results at the private writer-adapter boundary. Native end-to-end tests
   still exercise the real packaged writer.

## Evidence and go/no-go

1. Demo a normal caller that streams a snapshot and commits without
   platform-specific code. Independently exercise a real application other
   than the blob store with the packaged API, including a failure and
   recovery scenario. Record what code the application can remove and resolve
   feedback that would otherwise require its own platform-specific workaround.
2. Test lifecycle and namespace invariants on native runners. Include absent
   and existing destinations, reader observations, process termination around
   write and publication, discard and collision ownership, permissions,
   buffering failures, and the full publication/error matrix. Use both
   ordinary and caller-owned staging names wherever the same claim applies.
3. Qualify Windows using [the Windows contract](CONTRACT.md) on the pinned
   Windows runner and a current compatibility runner. Publish the exact
   commit, packaged version, toolchains, actual test volumes, commands,
   phase counts and reproduction data. Keep durable access to the release
   evidence beyond the routine CI artifact retention period. Document
   separately any process termination, system crash or power-loss testing.
4. Verify that the package builds for real downstream consumers on the
   declared MSRV with locked CI dependencies and a fresh resolution. Exercise
   both basic and detailed APIs, target-specific dependency graphs,
   formatting, lint, docs, package contents and applicable licenses. Compare
   dependencies and sustained small and streamed-write performance to the
   corresponding existing implementation on disclosed workloads. Define an
   acceptable regression with the consumers before using the result to decide
   adoption. Make performance claims only with measurements.
5. Publish `0.1.0` only if the independent package route passes the evidence
   and consumer gates and has owners for CI, platform behavior, security
   response and upstream tracking. A registry release and a green package
   build are inputs to [store adoption](MIGRATION.md), which has its own
   compatibility and qualification gates.
