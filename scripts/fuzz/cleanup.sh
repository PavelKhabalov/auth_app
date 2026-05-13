#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/common.sh"

echo "Cleaning fuzz logs, reports, and generated artifacts..."

rm -rf \
  "$CRASH_DIR/cargo-fuzz/corpus" \
  "$CRASH_DIR/cargo-fuzz/artifacts" \
  "$CRASH_DIR/afl/out" \
  "$CRASH_DIR/afl/target" \
  "$CRASH_DIR/honggfuzz/workspace" \
  "$CRASH_DIR/honggfuzz/target"

rm -f \
  "$LOG_DIR/cargo-fuzz.log" \
  "$LOG_DIR/afl.log" \
  "$LOG_DIR/honggfuzz.log" \
  "$REPORT_DIR/cargo-fuzz.md" \
  "$REPORT_DIR/afl.md" \
  "$REPORT_DIR/honggfuzz.md"

mkdir -p \
  "$CRASH_DIR/cargo-fuzz" \
  "$CRASH_DIR/afl" \
  "$CRASH_DIR/honggfuzz" \
  "$LOG_DIR" \
  "$REPORT_DIR"

echo "Cleanup complete."
