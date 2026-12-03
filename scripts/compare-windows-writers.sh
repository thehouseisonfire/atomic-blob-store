#!/usr/bin/env bash
set -euo pipefail

baseline=926f5751a6062c253f820eb3f0f105f68005426a
root=$(mktemp -d)
cleanup() {
    git worktree remove --force "$root/baseline"
    python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$root"
}
git worktree add --detach "$root/baseline" "$baseline"
trap cleanup EXIT

report="$PWD/windows-validation/writer-comparison"
mkdir -p "$report"
{
    printf 'baseline=%s\n' "$baseline"
    printf 'candidate=%s\n' "$(git rev-parse HEAD)"
    printf 'temp_root=%s\n' "$root"
    rustc -Vv
    cargo -V
    git diff "$baseline" HEAD -- tests/fixtures/v1
} | tee "$report/environment.txt"
git diff --quiet "$baseline" HEAD -- tests/fixtures/v1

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
