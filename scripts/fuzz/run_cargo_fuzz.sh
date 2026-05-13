#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/common.sh"

DURATION="${1:-30}"
CORPUS_DIR="$CRASH_DIR/cargo-fuzz/corpus"
ARTIFACT_DIR="$CRASH_DIR/cargo-fuzz/artifacts"
LOG_FILE="$LOG_DIR/cargo-fuzz.log"
REPORT_FILE="$REPORT_DIR/cargo-fuzz.md"

mkdir -p "$CORPUS_DIR" "$ARTIFACT_DIR"
cp -n "$SEED_DIR"/* "$CORPUS_DIR"/ 2>/dev/null || true

{
  echo "# cargo-fuzz run"
  echo "duration_seconds=$DURATION"
  echo "corpus_dir=$CORPUS_DIR"
  echo "artifact_dir=$ARTIFACT_DIR"
  echo "timing_scope=fuzzing_only"
} > "$REPORT_FILE"

# Build first so the requested duration only applies to fuzzing.
cargo +nightly fuzz build auth_inputs \
  --fuzz-dir "$ROOT_DIR/fuzz" \
  2>&1 | tee "$LOG_FILE"

cargo +nightly fuzz run auth_inputs \
  --fuzz-dir "$ROOT_DIR/fuzz" \
  "$CORPUS_DIR" \
  -- \
  -max_total_time="$DURATION" \
  -artifact_prefix="$ARTIFACT_DIR/" \
  2>&1 | tee -a "$LOG_FILE"
