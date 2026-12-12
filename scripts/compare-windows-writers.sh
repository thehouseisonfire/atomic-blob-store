#!/usr/bin/env bash
set -euo pipefail

baseline="${1:?expected a baseline commit SHA}"
if [[ ! "$baseline" =~ ^[0-9a-f]{40}$ ]]; then
    echo "expected a full Git commit SHA" >&2
    exit 1
fi
git merge-base --is-ancestor "$baseline" HEAD
git diff --quiet "$baseline" HEAD -- tests/fixtures/v1
root=$(mktemp -d)
cleanup() {
    git worktree remove --force "$root/baseline"
    rm -rf "$root"
}
git worktree add --detach "$root/baseline" "$baseline"
trap cleanup EXIT
mkdir -p "$root/samples"
samples_root=$(cd "$root/samples" && pwd -W)
export TEMP="$samples_root" TMP="$samples_root"
if [[ ! "$samples_root" =~ ^[A-Za-z]:/ ]]; then
    echo "comparison requires a local Windows temporary path" >&2
    exit 1
fi
drive="${samples_root:0:2}"

report="$PWD/windows-validation/writer-comparison"
mkdir -p "$report"
{
    printf 'baseline=%s\n' "$baseline"
    printf 'candidate=%s\n' "$(git rev-parse HEAD)"
    printf 'temp_root=%s\n' "$samples_root"
    fsutil fsinfo drivetype "$drive"
    fsutil fsinfo volumeinfo "$drive"
    rustc -Vv
    cargo -V
    git diff "$baseline" HEAD -- tests/fixtures/v1
} | tee "$report/environment.txt"
grep -Eqi 'Fixed Drive' "$report/environment.txt"
grep -Eqi 'File System Name[[:space:]]*:[[:space:]]*NTFS' "$report/environment.txt"

for version in baseline candidate; do
    source="$PWD"
    if [[ "$version" == baseline ]]; then source="$root/baseline"; fi
    mkdir -p "$root/$version-interop/src"
    cp scripts/windows-writer-interop.rs "$root/$version-interop/src/main.rs"
    source=$(cd "$source" && pwd -W)
    cat > "$root/$version-interop/Cargo.toml" <<TOML
[package]
name = "$version-writer-interop"
version = "0.0.0"
edition = "2024"
[dependencies]
atomic-blob-store = { path = "$source" }
TOML
done
for pair in 'baseline candidate' 'candidate baseline'; do
    read -r from to <<< "$pair"
    root_path="$root/from-$from"
    cargo run --quiet --manifest-path "$root/$from-interop/Cargo.toml" -- prepare "$root_path"
    cargo run --quiet --manifest-path "$root/$to-interop/Cargo.toml" -- verify "$root_path"
    printf '%s -> %s passed canonical read and staging cleanup\n' "$from" "$to" | tee -a "$report/interop.txt"
done

run_benchmarks() {
    local version=$1 directory=$2 iteration=$3
    (
        cd "$directory"
        for workload in complete streaming; do
            local size=4096
            if [[ "$workload" == streaming ]]; then size=4194304; fi
            cargo run --quiet --release --locked -p atomic-blob-store-benchmarks \
                --bin atomic-blob-store-bench -- persistence file-store \
                --operation save-replace --io-mode "$workload" --payload-size "$size" \
                --samples 50 > "$report/$version-$iteration-$workload.json"
        done
    )
}
run_benchmarks baseline "$root/baseline" 1
run_benchmarks candidate "$PWD" 1
run_benchmarks candidate "$PWD" 2
run_benchmarks baseline "$root/baseline" 2
