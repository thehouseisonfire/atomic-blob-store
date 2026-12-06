# Proposed Windows contract for the atomic file writer

This is the acceptance contract for the writer proposed in [PLAN.md](PLAN.md).
It describes the Windows behavior the package must substantiate before
release. The blob store's current backend has its own [qualification record](RELEASE.md).

## Environment and visibility

The contract covers ordinary files in trusted application-controlled
directories on local fixed NTFS volumes. Callers coordinate writers and keep
the destination directory, its ancestors, and the staging namespace stable
throughout the operation. A package release identifies the actual tested
Windows versions and configurations. Remote shares, redirected storage,
non-NTFS filesystems, and reparse-point behavior have no qualification under
this contract.

Opening the writer and writing to staging leave the canonical name alone.
After an abrupt process termination, reopening an initially present
destination yields either the complete old file or the complete new file.
An initially absent destination remains absent or yields the complete new
file. These are empirical visibility expectations for the tested conditions.
A staging entry, possibly partial, can survive termination. Application
validation, all writes, and any outer buffering must finish successfully
before the application requests commit.

The operation replaces one directory entry. Applications provide any
coordination needed for multiple writers, locking, or transactions. Path
validation prevents accidental aliasing and malformed input within the
supported path forms. The trust boundary excludes hostile namespace changes.

## Paths and staging

- Resolve the destination's relative path once during open and anchor all
  later operations to that location. Derive the staging path from the same
  resolved parent. Test that a later current-directory change cannot redirect
  commit or cleanup. Preserve non-Unicode path units and use NUL-terminated
  UTF-16 for native calls. Define the supported ordinary and extended-length
  forms explicitly. Reject unsupported forms before creating anything.
- Accept an explicit staging name only as a single nonempty ordinary sibling
  filename. Validate the raw input before normalization so a trailing
  separator or a dot component cannot silently disappear. Reject embedded
  NUL, either separator, prefixes, alternate data stream syntax, invalid file
  characters, reserved device aliases (including aliases with extensions),
  and trailing dots or spaces. Apply equivalent ordinary-file rules to the
  destination leaf and reject ambiguous device namespace paths. Preserve
  legitimate extended-length local paths. Qualify UNC syntax and I/O
  separately if the API chooses to support them.
- Establish that neither the primary staging name nor an automatically
  generated alias can address the destination **before** staging creation.
  Byte inequality and an existence check are insufficient for an initially
  absent destination. Cover case folding, Win32 normalization and NTFS 8.3
  aliases, including a short alias that would only exist after creation.
  Use provably distinct generated names. For caller-owned staging, an
  intentionally restricted naming profile is acceptable if it covers every
  V1 blob name and is documented and tested on a short-name-enabled volume.
  Reject combinations the implementation cannot establish as distinct.
  An existence or identity check after creation cannot restore this invariant.
- Prototype an uppercase, 8.3-compatible generated component with a fixed
  library prefix and a random remainder, and verify that it never acquires a
  different short alias. For explicit naming, a candidate profile restricts
  both leaves to ordinary ASCII names, requires the destination base to
  exceed eight characters, and rejects case-insensitive equality. This
  covers V1 blob names and rules out 8.3 aliases as canonical destination
  names. Qualify the profile on actual NTFS before relying on it.
- Create staging exclusively with `CREATE_NEW` or an equivalent operation.
  The writer owns the staging entry only after successful creation. Existing
  names, aliases, and collisions remain untouched. Bound retries for
  library-generated collisions. An explicit-name collision surfaces for the
  caller to handle. No late write, flush, or publication error is a naming
  collision.
- Start with the qualified store's exclusive sharing mode and
  `FILE_FLAG_WRITE_THROUGH`. Release the writer's handle before publication
  or cleanup. If the API exposes handle duplication, document that all
  duplicates must be closed before finalization. A safe managed file handle
  does not furnish a separately reportable close error. Discard reports
  observable cleanup errors.

[Windows naming rules](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) ·
[Relative path resolution](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfullpathnamew) ·
[Creation, sharing and write-through flags](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)

## Publication and synchronization

1. Request staging-file synchronization with `FlushFileBuffers` or a
   confirmed equivalent.
2. Release the writer's handle. Keep exclusive cleanup ownership of the
   staging pathname until publication is attempted or ownership is explicitly
   relinquished.
3. Publish with a same-directory native move. The initial baseline uses
   `MoveFileExW` with `MOVEFILE_WRITE_THROUGH`, then adds
   `MOVEFILE_REPLACE_EXISTING` only when the first call reports an existing
   destination. That transition selects the existing-destination path. Sharing,
   access, and ambiguous move failures are returned directly. A single
   replacing move may replace this sequence only after equivalent native
   evidence. The operation uses neither delete-then-rename nor cross-volume
   copy fallback.

Windows success means the staging sync and write-through move requests
returned successfully. The writer does not perform parent-directory sync on
Windows. The documented copy-and-delete behavior of `MOVEFILE_WRITE_THROUGH`
does not establish a same-volume directory durability guarantee. Storage
hardware, system crashes and arbitrary power loss require separate
substantiation. The blob store's checked directory flush remains an
application-specific operation.

[FlushFileBuffers](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers) ·
[MoveFileExW flags](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw)

## Failure and staging states

The canonical column assumes the supported environment and coordinated
writers. “Previous” means the complete old file or absence, as applicable.

| Boundary or result | Canonical name | Staging and recovery |
| --- | --- | --- |
| Open fails before acquiring staging ownership | Previous | A pre-existing collision is untouched. |
| Writing fails, or caller discards or drops before commit | Previous | Explicit discard reports cleanup errors. Drop makes a best-effort cleanup attempt unless the caller has chosen to retain staging. A surviving file may be partial. |
| Final staging sync fails | Previous | `NotPublished`. A named staging entry may survive according to the documented retention policy. Do not assume its contents are durable or complete. |
| A publication error proves no publication | Previous | `NotPublished`. Report the possible staging path. |
| A publication error leaves the result uncertain | Previous or complete new file | `Unknown`. Leave any surviving staging untouched and report the attempted staging path. The caller reopens the canonical name before retrying. |
| Successful Windows publication | Complete new file | The staging name has been consumed. |

A generic Win32 code such as `ERROR_ACCESS_DENIED` or
`ERROR_SHARING_VIOLATION` alone does not establish the result of an arbitrary
failed move. Begin with `Unknown` for publication errors lacking an
operation-specific basis for stronger classification. Injected pre-effect
failures verify implementation behavior. They do not prove what the OS
guarantees. Preserve the raw OS code regardless of outcome. Any path in an
error is diagnostic and can be missing, reused, or inaccessible at inspection
time. After opening fails late, release any newly created staging that the
writer can prove it owns and has not handed back to the caller.

## Open handles and metadata

Sharing conflicts, active mappings, and executable-image mappings can block
replacement. `FILE_SHARE_DELETE` permits certain access combinations and does
not by itself promise a successful replacement. Where replacement succeeds
with an old handle or mapping still open, observe its original file object
and verify fresh canonical opens see the new one. Characterize the actual
outcomes and capture native errors when replacement is rejected.

The new file obtains metadata from staging, including applicable directory
inheritance at creation. Destination ACLs, owner, timestamps, attributes,
file identity, encryption and compression state, and alternate data streams
are outside the preservation contract. A deployment that requires particular
access controls must arrange safe staging permissions before writing
sensitive bytes and verify the effective permissions on the resulting file.
Metadata-preserving replacement would need a separate contract and evidence.

[CreateFileW sharing and security parameters](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) ·
[ReplaceFileW metadata and failure behavior](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)

## Required native evidence

- Test absent and existing destinations, both staging-name modes, collisions
  and alias rejection, absolute and relative paths, a current-directory
  change in an isolated process, extended-length and non-Unicode paths,
  access controls, discard, and abandoned staging.
- Inject failures at creation, staging sync and the move-call boundary.
  Exercise the initial move and the replace branch. Model both outcomes of
  ambiguity, move-then-error and failed-without-move, and assert canonical and
  staging state by reopening. Include a genuine sharing conflict and the
  mapping cases above. Confirm that the raw error survives conversion.
- Run deterministic child termination around staging writes, staging sync,
  publication and after publication. Pair this with a randomized process
  termination campaign that actually observes successful creations and
  replacements. Check complete payload candidates and allowed staging states.
  A kill count by itself is insufficient.
- Qualify the actual test root as local fixed NTFS and record the volume,
  short-name configuration relevant to alias tests, runner image, toolchain,
  command, seed, attempt counts by case, and publication progress. Keep
  reproduction bundles and durable release evidence. Report skipped
  functionality tests explicitly. A skipped case cannot substantiate the
  corresponding contract claim.
