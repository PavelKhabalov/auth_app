#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/common.sh"

DURATION="${1:-30}"
AFL_OUT="$CRASH_DIR/afl/out"
AFL_TARGET_DIR="$CRASH_DIR/afl/target"
AFL_BIN="$AFL_TARGET_DIR/debug/auth-app-afl"
LOG_FILE="$LOG_DIR/afl.log"
REPORT_FILE="$REPORT_DIR/afl.md"

mkdir -p "$AFL_OUT" "$AFL_TARGET_DIR"

{
  echo "# afl.rs run"
  echo "duration_seconds=$DURATION"
  echo "seed_dir=$SEED_DIR"
  echo "output_dir=$AFL_OUT"
  echo "target_dir=$AFL_TARGET_DIR"
  echo "timing_scope=fuzzing_only"
} > "$REPORT_FILE"

export AFL_EXIT_WHEN_DONE=1
export CARGO_TARGET_DIR="$AFL_TARGET_DIR"

pushd "$ROOT_DIR/fuzz/afl" >/dev/null
cargo afl build --bin auth-app-afl 2>&1 | tee "$LOG_FILE"
cargo afl fuzz \
  -i "$SEED_DIR" \
  -o "$AFL_OUT" \
  -V "$DURATION" \
  "$AFL_BIN" \
  2>&1 | tee -a "$LOG_FILE" || true
popd >/dev/null
