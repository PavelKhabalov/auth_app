#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/common.sh"

DURATION="${1:-30}"
HFUZZ_WS="$CRASH_DIR/honggfuzz/workspace"
HFUZZ_TARGET_DIR="$CRASH_DIR/honggfuzz/target"
LOG_FILE="$LOG_DIR/honggfuzz.log"
REPORT_FILE="$REPORT_DIR/honggfuzz.md"

mkdir -p "$HFUZZ_WS" "$HFUZZ_TARGET_DIR"

{
  echo "# honggfuzz-rs run"
  echo "duration_seconds=$DURATION"
  echo "seed_dir=$SEED_DIR"
  echo "workspace_dir=$HFUZZ_WS"
  echo "target_dir=$HFUZZ_TARGET_DIR"
  echo "replay=./scripts/fuzz/replay_honggfuzz.sh <crash_file>"
  echo "timing_scope=fuzzing_only"
} > "$REPORT_FILE"

export HFUZZ_WORKSPACE="$HFUZZ_WS"
export CARGO_TARGET_DIR="$HFUZZ_TARGET_DIR"

pushd "$ROOT_DIR/fuzz/honggfuzz" >/dev/null
cargo hfuzz build 2>&1 | tee "$LOG_FILE"
HFUZZ_RUN_ARGS="--run_time $DURATION" cargo hfuzz run auth-app-honggfuzz 2>&1 | tee -a "$LOG_FILE" || true
popd >/dev/null
