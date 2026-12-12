# Adopting a reusable atomic writer in atomic-blob-store

Adopt the writer only after it demonstrates an independent use case and
matches the store's save behavior. [PLAN.md](PLAN.md) defines the product and
publication gates. [CONTRACT.md](CONTRACT.md) defines the proposed Windows
writer contract. This document defines the store's integration and how to
decide whether it is ready to ship.

## 1. Establish the current baseline

Capture the store revision, lockfile, dependency graph, packaged consumer
results, and native evidence. Use the [release runbook](RELEASE.md) and
[Windows evidence checklist](TODO.md). Record the actual Windows call sequence
and staging states for complete and streaming saves. Compare small complete
writes and sustained streaming saves on the same local filesystem with the
same toolchain and sync policy.

The baseline can qualify a release of the current store independently of this
work. Prototyping may use an exact development revision. A shipping migration
requires a released dependency with the behavior and evidence reviewed below.

## 2. Integrate at the save boundary

Add a small private adapter for opening a writer, handling write/validation
failures, and finalizing a save. Start with the Windows backend, where the
dependency replaces the most in-tree code. Move Unix only when the candidate
matches the current permission policy, directory-relative behavior, and sync
sequence. A Windows-only adoption is a valid endpoint if changing Unix offers
little value or weakens proven semantics.

The Windows adapter pins the published `atomic-write-file-xplat` 0.1.1.
It uses the native backend on paths the writer rejects during validation,
such as UNC paths. Once staging is created, that backend owns the operation
through commit or cleanup.

- Keep envelope generation and validation in the store. Complete saves write
  header, payload, and checksum. Streaming saves use the existing bounded
  envelope writer and reach commit only after the length and EOF checks and
  the existing input-complete transition. The writer does not own scheduling
  or cancellation.
- On Windows, generate the existing
  `<canonical>.tmp-v1.save.<64 lowercase hex>` name and pass only that
  component to the writer. Join against the resolved destination parent in
  the writer. Verify that every [valid V1 suffix](FORMAT.md#paths-and-owned-names)
  fits its naming profile. Retry only a collision reported by exclusive
  staging creation. Never retry from a write or finalization error or
  remove a file that another operation already owned.
- Preserve the existing staging-state expectations. On Windows, write or
  sync failures in complete saves may leave owned staging. For streaming
  input, write or staging-sync failures and cancellation before input
  completion, attempt to discard owned staging without masking the primary
  error. Once input is complete, the accepted stream can still commit after
  caller cancellation. If finalization is blocked after staging sync and
  before publication, or the move reports an error, retain any surviving
  staging as the current store does. Compare the exact deterministic and
  interruption cases before changing any expectation. Treat changes to
  ordinary cleanup behavior as a separate reviewed change.
- After successful Windows publication, continue calling the store's
  checked namespace-directory flush and report its failures as post-commit.
  Keep clear, quarantine, their timestamp and sync behavior, inspection,
  and age-gated cleanup in the store. Keep the native helpers and
  dependencies those operations still use.
- On Unix, preserve mode `0o600` as filtered by umask and explicitly
  disable destination mode and owner preservation. The existing Unix
  dependency already syncs the parent directory after rename. Require
  equivalent sync in the replacement backend, without adding a second sync
  in the store. Default Unix staging names remain dependency-owned.

## 3. Preserve observable failures

Use detailed writer errors internally where needed. Convert to the original
`io::Error` when filling the store's public error so `kind()` and
`raw_os_error()` retain their meaning.

| Failure boundary | Existing store mapping to preserve |
| --- | --- |
| Staging open and exclusive creation | `Io` with `OpenAtomicWriter` |
| Envelope emission or Windows staging flush | `Io` with `WriteEnvelope` |
| Windows move or Unix commit failure, including Unix parent sync | `AtomicCommit` |
| Store-specific Windows directory open or flush after publication | `Io` with `SyncNamespaceDirectory` |

Source I/O, early EOF, extra input, and cancellation continue to follow their
current rules. Keep the reload guidance for every `AtomicCommit` error.
Use the dependency outcome to manage staging ownership and test internal
behavior. The public store error variant remains the same even when the
writer distinguishes pre-publication, ambiguous, and post-publication errors.

## 4. Move tests with the responsibilities

The dependency owns deterministic syscall injection, staging ownership and
path validation, publication outcome tests, and its own native interruption
qualification. Place store-only injected failures at the private adapter
boundary or at existing store stages. Keep native integration runs wired to
the real dependency. Avoid a production dependency feature that exposes
mock syscalls. Before removing an old test, identify which new test verifies
its original assertion and which layer owns it.

- Exercise complete and streaming create and replacement through both
  facades. Compare exact canonical paths and bytes using the immutable V1
  fixtures, including reads of pre-migration data. Verify that switching
  builds requires no rewrite.
- Exercise source failure, early EOF, trailing input, cancellation before and
  after acceptance, staging/write/flush errors, both outcomes of ambiguous
  publication, and Windows post-publication namespace sync failures. Reopen
  via a fresh store to verify canonical state. Confirm raw native error
  codes are observable wherever they were before.
- Check exact Windows staging names, collisions without consuming input,
  and that aged staging from either build is recognized by the other.
  Check that recent and unrelated files survive cleanup, as do clear and
  quarantine entries wherever the existing cleanup rules require it.
- Preserve native interruption, sharing, mapping, extended-path and
  non-Unicode coverage. Run the post-migration store soak on qualified
  local NTFS for the exact candidate commit, including both Windows runners.
  Use the dependency's native evidence for its own failure claims. The
  store soak additionally validates V1 envelopes, stream acceptance and
  store-level namespace handling. Set the Windows workflow's
  `writer_baseline` input to the baseline commit to run same-volume
  interoperability and timing comparisons.
- Run per-key FIFO, cross-key progress, flush and close, model tests, and
  packaged blocking and Tokio consumer suites. On Unix also verify
  permissions and post-rename sync error handling.
- Run the standard [repository validation commands](AGENTS.md#build-test-and-development-commands).
  Verify Rust 1.85 with the store's lockfile and with independently resolved
  package consumers. Check the target dependency graphs and that the
  blocking-only package still excludes Tokio.

## 5. Decide whether to ship

Review the diff alongside the writer's packaged-consumer evidence and the
store's native qualification and baseline comparison. Adoption should remove
save-specific platform code and give the store a supported recovery contract.
If the adapter still has to reproduce the writer's native workflow, the
resulting dependency offers little leverage. Hold adoption if compatibility,
evidence, maintenance ownership, or the agreed performance criteria fall
short.

Keep the integration in a focused change that can be reverted independently
of unrelated cleanup. Use the released registry dependency and record its
exact validated version, qualification commit, artifacts and relevant
trade-offs in [RELEASE.md](RELEASE.md). Update the crate docs, README, format
documentation and changelog to reflect the platform routing and observable
behavior that actually shipped. Preserve the existing V1 identity so a
pre-migration build remains a rollback path. There is no data migration.
