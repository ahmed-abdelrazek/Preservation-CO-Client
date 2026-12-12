#!/usr/bin/env bash
# Builds only the Windows 10+ x86 account helper, never the rewritten game.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
select_engine
image=preservation-co-lab-rust:1.100.1-x86
if [[ "${1:-}" = --build-image ]]; then "$ENGINE" build -f "$REPO_ROOT/tools/server-lab/Dockerfile.windows-x86" -t "$image" "$REPO_ROOT";elif [[ $# -gt 0 ]];then echo 'Usage: legacy-account.sh [--build-image]' >&2;exit 2;fi
output="$REPO_ROOT/dist/tools/windows-x86";mkdir -p "$output"
RUST_IMAGE="$image"
prepare_run
run=("${RUN[@]}" -e CARGO_TARGET_DIR=/build/target)
"$ENGINE" "${run[@]}" "$image" cargo test --locked --manifest-path tools/legacy-account/Cargo.toml
"$ENGINE" "${run[@]}" "$image" cargo build --locked --release --target i686-pc-windows-gnu --manifest-path tools/legacy-account/Cargo.toml
"$ENGINE" "${run[@]}" --mount "type=bind,source=$output,target=/artifacts" "$image" cp /build/target/i686-pc-windows-gnu/release/legacy-account.exe /artifacts/legacy-account.exe
