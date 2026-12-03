# Recorded results

The checked-in JSON captures Linux/Btrfs/NVMe characterization runs from
2026-07-21 through 2026-07-26. It includes envelope throughput, payload sweeps,
durable complete and streaming I/O, coordination scaling, lifecycle resources,
maintenance barriers, and source/destination backpressure.

The original runs used Rust 1.96.1 while the workspace MSRV was and remains
1.89. Results include environment metadata and raw distributions. Host
frequency and scheduling drift were material, so paired repeats are stronger
evidence than non-interleaved before/after sweeps. No macOS, native Windows,
cold-cache, edge-device, CPU-utilization, or physical-device write-amplification
claim should be inferred from these files.

## Windows atomic-writer prototype

The writer commit was `2e9333086502a1edbfa3686428b18b837d382edd`.
The store at `b29cb3f0826a6e2d6fded403faf003a60b56ad73` ran native
qualification. The comparison ran at
`a523b88d698d9eb8f4a422acc2dfb98f28d0d73c` against baseline
`926f5751a6062c253f820eb3f0f105f68005426a`. The comparison commit changed
the workflow and its interoperability fixture. The store source, manifest,
lockfile, and tests matched the qualification commit.

The writer passed native tests and its extracted-package checkpoint consumer
on both Windows runners. Both roles observed an actual 8.3 alias on their
fixed NTFS test roots. Linux passed on Rust 1.85.0 and stable. The macOS
cross-check passed and the native macOS jobs were queued when this record
was written.
[Writer workflow](https://github.com/thehouseisonfire/rust-atomic-write-file/actions/runs/47011511272) ·
[Windows Server 2022 writer evidence](https://github.com/thehouseisonfire/rust-atomic-write-file/actions/runs/47011511272/artifacts/15675491031) ·
[Current Windows writer evidence](https://github.com/thehouseisonfire/rust-atomic-write-file/actions/runs/47011511272/artifacts/15674323879)

The store passed its native suites, extracted-writer consumer builds, and both
process-interruption campaigns with seed `6840335469060923678`. All 80 root
reports identified local fixed NTFS. The qualification workflow's comparison
step failed because its fixture requested a zero cleanup age. The separate
comparison run used an aged and a recent staging file with a positive cleanup
threshold and passed in both directions. The store consumer run used an
extracted source snapshot because the writer is unpublished.

| Runner | Create attempts | Replace attempts | Observed completed replacements | Qualification artifact |
| --- | ---: | ---: | ---: | --- |
| `windows-2022` | 2,000 | 8,000 | 3,715 | [Result](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47012668992/artifacts/15676201684) |
| `windows-latest` | 400 | 1,600 | 493 | [Result](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47012668992/artifacts/15675353319) |

The comparison used Rust 1.85.0 on each runner, matched the synchronization
policy, and timed 50 replacements per batch. The table gives p50 latency
ranges across two batches per build. Complete saves used 4 KiB payloads and
streaming saves used 4 MiB. The results characterize these hosted runners.
The higher stream medians warrant checking on the intended deployment
filesystem before deciding adoption. No performance threshold was agreed for
the prototype.

| Runner | Workload | Baseline p50 | Prototype p50 |
| --- | --- | ---: | ---: |
| `windows-2022` | Complete | 18.42–18.50 ms | 19.25–19.85 ms |
| `windows-2022` | Streaming | 220.22–220.48 ms | 222.63–232.46 ms |
| `windows-latest` | Complete | 21.34–22.63 ms | 21.60–22.00 ms |
| `windows-latest` | Streaming | 249.86–256.17 ms | 262.16–262.52 ms |

[Windows Server 2022 raw comparison and interoperability evidence](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47013932337/artifacts/15674749610) ·
[Current Windows raw comparison and interoperability evidence](https://github.com/thehouseisonfire/atomic-blob-store/actions/runs/47013932337/artifacts/15675998987)
