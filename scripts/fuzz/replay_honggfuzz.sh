#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/common.sh"

CRASH_FILE="${1:-}"

if [[ -z "$CRASH_FILE" ]]; then
  echo "Usage: $0 <crash_file>"
  exit 1
fi

if [[ ! -f "$CRASH_FILE" ]]; then
  echo "Crash file not found: $CRASH_FILE"
  exit 1
fi

export HFUZZ_WORKSPACE="$CRASH_DIR/honggfuzz/workspace"

pushd "$ROOT_DIR/fuzz/honggfuzz" >/dev/null
cargo hfuzz run-debug auth-app-honggfuzz "$CRASH_FILE"
popd >/dev/null
