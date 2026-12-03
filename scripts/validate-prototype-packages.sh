#!/usr/bin/env bash
set -euo pipefail

root=$(mktemp -d)
cleanup() {
    python3 - "$root" <<'PYTHON'
import os
import shutil
import stat
import sys

def remove_read_only(function, path, error):
    if not isinstance(error[1], PermissionError):
        raise error[1]
    os.chmod(path, stat.S_IWRITE)
    function(path)

shutil.rmtree(sys.argv[1], onerror=remove_read_only)
PYTHON
}
trap cleanup EXIT
revision=$(sed -nE 's/^atomic-write-file-xplat = .*rev = "([0-9a-f]{40})".*/\1/p' Cargo.toml)
test "${#revision}" -eq 40
git clone --no-checkout https://github.com/thehouseisonfire/rust-atomic-write-file.git "$root/writer"
git -C "$root/writer" checkout --detach "$revision"
mkdir -p "$ATOMIC_BLOB_PACKAGE_EVIDENCE_DIR" "$root/extracted"
(
    cd "$root/writer"
    git rev-parse HEAD
    cargo package --locked
    cargo package --locked --list
) 2>&1 | tee "$ATOMIC_BLOB_PACKAGE_EVIDENCE_DIR/writer-package.log"
tar -xzf "$root/writer/target/package/atomic-write-file-xplat-0.1.0.crate" -C "$root/extracted"
ATOMIC_BLOB_PROTOTYPE_WRITER_SOURCE="$root/extracted/atomic-write-file-xplat-0.1.0" \
    scripts/validate-atomic-blob-package.sh
