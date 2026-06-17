#!/usr/bin/env bash
set -Eeuo pipefail

OUT_DIR="${1:-assets/cursors}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

python3 "$ROOT_DIR/download_scripts/download_openzone.py" "$OUT_DIR"
python3 "$ROOT_DIR/download_scripts/download_aosp.py" "$OUT_DIR"

echo "==> All assets done"
echo "Assets written to: $OUT_DIR"
