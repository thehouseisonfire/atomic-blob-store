# Release readiness

`0.1.4` uses `atomic-write-file-xplat` 0.1.1 for Windows saves on
paths its writer accepts. The native save backend handles other Windows
paths, such as UNC. The store reads V1 blobs written by earlier releases.

Engineering readiness requires the formatting, feature, test, lint,
documentation, package, dependency, terminology, compatibility-fixture, and
supported-target compile checks documented in this repository. Native platform
evidence is tracked separately and is not inferred from cross-compilation.
Before publication, manually dispatch `.github/workflows/windows.yml`
and require both the pinned `windows-2022` and compatibility
`windows-latest` jobs, including extracted-package consumers, to pass without
ignored failures.

Windows release evidence must come from the manually dispatched
[native Windows workflow](.github/workflows/windows.yml) and retain its
`atomic-blob-store-windows-2022-<run>-<attempt>` artifact URL in the release
notes. The artifact must show that every actual contract-test root resolved to
a local fixed NTFS volume, record Rust 1.85.0's exact `rustc -Vv`, and contain:

- the deterministic native failure and open-handle suite;
- the 10,000-attempt replacement/create interruption soak with seed, delays,
  completed replacements, environment reports, and any reproduction bundles;
- the ordinary debug/release, blocking/Tokio, Clippy, documentation, and
  extracted-package consumer results; and
- a successful `windows-latest` 2,000-attempt compatibility campaign.

Passing on another filesystem remains useful compatibility evidence but does
not substantiate the interruption contract. Stress timing does not prove that
every kill overlapped `MoveFileExW`, and a successful Windows
namespace-directory flush is an additional checked request, not a documented
equivalent of Unix directory `fsync`.

## 0.1.4 release qualification

[Run 49009098667](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49009098667)
passed for release candidate `f6f06e38e8c2aa396eb306d5065e93b1e77d8cb2` on
both Windows runners. The native suites and extracted blocking and Tokio
consumers passed. All 80 environment reports identified local fixed NTFS
roots. Both runners used Rust 1.85.0
(`4d91de4e48198da2e33413efdcd9cd2cc0c46688`), Cargo 1.85.0
(`d73d2caf9 2024-12-31`), and seed `6840335469060923678`.

| Runner | Create attempts | Replace attempts | Observed completed replacements | Evidence |
| --- | ---: | ---: | ---: | --- |
| `windows-2022` | 2,000 | 8,000 | 3,395 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49009098667/artifacts/16632435760) |
| `windows-latest` | 400 | 1,600 | 598 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49009098667/artifacts/16632047038) |

The Rust 1.85 Linux workspace and blocking-only tests, Clippy, documentation,
packaged consumers, and crates.io publish dry run also passed.

## 2026-12-12 Windows writer migration qualification

The [native migration workflow](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49005702412)
qualified commit `6afd027be4d15c00ec7374afce6fc9b2526e34f7` with
`atomic-write-file-xplat` 0.1.1 from crates.io. All 80 environment reports
identified local fixed NTFS test roots. Both jobs used the
`x86_64-pc-windows-msvc` build of Rust 1.85.0
(`4d91de4e48198da2e33413efdcd9cd2cc0c46688`), Cargo 1.85.0
(`d73d2caf9 2024-12-31`), and seed `6840335469060923678`.

| Runner | Create attempts | Replace attempts | Observed completed replacements | Evidence |
| --- | ---: | ---: | ---: | --- |
| `windows-2022` | 2,000 | 8,000 | 4,911 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49005702412/artifacts/16629914128) |
| `windows-latest` | 400 | 1,600 | 981 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/49005702412/artifacts/16630537384) |

The native suites and extracted blocking and Tokio package consumers passed.
The baseline `291e2693a8a85d33d5e967d9d3fe9d3382d0adce` and candidate read
each other's canonical blobs and agreed on which staging files cleanup
could remove. The migration commit was merged with the same tree.

The comparison used the same volume and included synchronization. Each range
is the p50 across two batches of 50 replacements per build. The results
showed no consistent latency regression on the hosted runners.

| Runner | Save workload | Baseline p50 | Candidate p50 |
| --- | --- | ---: | ---: |
| `windows-2022` | 4 KiB complete | 19.33–19.92 ms | 19.26–19.43 ms |
| `windows-2022` | 4 MiB streaming | 229.44–231.01 ms | 224.55–228.38 ms |
| `windows-latest` | 4 KiB complete | 19.43–20.89 ms | 18.79–19.95 ms |
| `windows-latest` | 4 MiB streaming | 223.71–241.16 ms | 226.30–228.81 ms |

## 2026-08-13 Windows qualification evidence

Workflow [31758613077](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/31758613077)
passed at commit `0e0878e55988223e8972bf342b3115322a97dbf4` on both runners.
The retained artifacts are
[windows-2022](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/31758613077/artifacts/9203950620)
and
[windows-latest](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/31758613077/artifacts/9203846474).

- All 80 contract-test environment reports identified a local fixed NTFS root.
- `windows-2022` completed 10,000 termination attempts (2,000 create and 8,000
  replace), observing 2,271 completed replacements.
- `windows-latest` completed 2,000 attempts (400 create and 1,600 replace),
  observing 647 completed replacements.
- Both used seed `6840335469060923678`, Rust 1.85.0
  (`4d91de4e48198da2e33413efdcd9cd2cc0c46688`), and Cargo 1.85.0
  (`d73d2caf9 2024-12-31`).
- The deterministic native suite, streaming state matrix, mapping and external
  writer characterization, debug/release and feature suites, Clippy, docs, and
  extracted blocking/Tokio consumers passed on both runners.

Before publication, maintainers must still explicitly accept compatibility,
security-response, documentation, CI, and release-cadence ownership. The
public API and V1 format must also receive feedback from an external,
independent application consumer, with actionable feedback resolved and
affected validation rerun. Publication and external outreach are intentionally
outside this repository change.
