# Release readiness

`0.1.3` uses the in-tree Windows backend.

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

## Windows qualification before the latest dependency update

Workflow [46993830152](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/46993830152)
passed at `f8fe34d6f8b33d90b9bb5def474ec3594af1de25`. Both runners
reported 80 qualified local fixed NTFS test roots and observed completed
replacements with seed
`6840335469060923678`.

| Runner | Termination attempts | Completed replacements | Evidence |
| --- | ---: | ---: | --- |
| `windows-2022` | 10,000 | 2,704 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/46993830152/artifacts/15666442612) |
| `windows-latest` | 2,000 | 553 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/46993830152/artifacts/15665523013) |

## 0.1.3 Windows qualification

The [full release workflow](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47697413935)
passed at `3a56807b273fdab1b94b94dad7c474960a341d18`. The release uses the
same implementation and dependency lockfile. All 80 reported test roots
were on local fixed NTFS. Both runners used Rust 1.85.0, Cargo 1.85.0,
and seed `6840335469060923678`. Both native suites and extracted blocking
and Tokio consumers passed.

| Runner | Termination attempts | Completed replacements | Evidence |
| --- | ---: | ---: | --- |
| `windows-2022` | 10,000 | 4,729 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47697413935/artifacts/16008271700) |
| `windows-latest` | 2,000 | 393 | [Artifact](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47697413935/artifacts/16007842325) |

## 0.1.3 local and downstream validation

The Linux workspace and blocking-only tests, Clippy, documentation,
Rust 1.85 package build, and extracted blocking and Tokio consumer tests
passed.

The rumqtt session-store adapter and downstream consumer suites passed
against the extracted candidate on Linux at rumqtt revision
`78a2eb078e48e84fdb02ef68a473384069862031`. This exercised MQTT 3.1.1
and MQTT 5 checkpoint bytes, namespace isolation, and process restart
and fault recovery. Independent maintainer feedback is tracked separately.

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

Maintenance covers compatibility, security response, documentation, CI, and
release cadence. The automated rumqtt compatibility results above are
separate from independent consumer feedback on the public API and V1 format.
