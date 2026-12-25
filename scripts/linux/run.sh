#!/usr/bin/env bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/common.sh"
if [[ "${1:-}" = --help ]]; then echo 'Experimental text: --experimental-unicode; --check-unicode NEW_DIRECTORY. Prepare fonts with unicode-fonts.sh. Network encoding remains GBK.'; fi
if [[ "${1:-}" = --help ]]; then echo "Usage: run.sh [--release] [--assets PATH] [--server-catalog PATH] [--offline [--offline-snapshot PROBE.json]] [--map ID] [--body 1..4] [--scene] [--check-assets] [--check-online-world PROBE.json] [--check-world-ui PROBE.json NEW_DIRECTORY] [--check-actor-assets PROBE.json NEW_DIRECTORY] [--check-online-warmup NEW_REPORT.json] [--export-npc-dialog NEW.png] [--help-only] (online by default)"; exit 0; fi
profile=debug; assets=""; options=(); help=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --release) profile=release; shift;;
        --assets) assets="${2:?Missing assets path}"; shift 2;;
        --map|--body) options+=("$1" "${2:?Missing option value}"); shift 2;;
        --server-catalog) options+=("$1" "$(resolve_project_path "${2:?Missing catalog path}")"); shift 2;;
        --offline-snapshot|--check-online-world|--check-online-warmup|--export-npc-dialog) options+=("$1" "$(resolve_project_path "${2:?Missing snapshot path}")"); shift 2;;
        --check-unicode) options+=("$1" "$(resolve_project_path "${2:?Missing Unicode output directory}")"); shift 2;;
        --check-login-intro) options+=("$1" "$(resolve_project_path "${2:?Missing intro output directory}")"); shift 2;;
        --experimental-unicode) options+=("$1"); shift;;
        --check-world-ui|--check-actor-assets) options+=("$1" "$(resolve_project_path "${2:?Missing snapshot path}")" "$(resolve_project_path "${3:?Missing new output directory}")"); shift 3;;
        --check-assets|--scene|--online|--offline) options+=("$1"); shift;;
        --help-only) help=true; shift;;
        *) echo "Unknown option: $1" >&2; exit 2;;
    esac
done
binary="$REPO_ROOT/dist/linux-x64/$profile/conquer-sandbox"
[[ -f "$binary" ]] || { echo "Build first: bash scripts/linux/verify.sh build-linux" >&2; exit 1; }
if "$help"; then exec "$binary" --help; fi
if [[ -n "$assets" ]]; then
    assets="$(resolve_project_path "$assets")"
    exec "$binary" --assets "$assets" "${options[@]}"
fi
exe_dir="$(dirname -- "$binary")"
if [[ ! -e "$exe_dir/data.wdf" && ! -e "$exe_dir/ini" && -d "$REPO_ROOT/assets/5065" ]]; then
    exec "$binary" --assets "$REPO_ROOT/assets/5065" "${options[@]}"
fi
exec "$binary" "${options[@]}"
