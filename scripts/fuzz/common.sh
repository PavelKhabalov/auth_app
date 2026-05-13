#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SEED_DIR="$ROOT_DIR/scripts/fuzz/seeds"
APPENDIX_DIR="$ROOT_DIR/docs/fuzz/appendix"
CRASH_DIR="$APPENDIX_DIR/crashes"
LOG_DIR="$APPENDIX_DIR/logs"
REPORT_DIR="$APPENDIX_DIR/reports"

mkdir -p \
  "$SEED_DIR" \
  "$CRASH_DIR/cargo-fuzz" \
  "$CRASH_DIR/afl" \
  "$CRASH_DIR/honggfuzz" \
  "$LOG_DIR" \
  "$REPORT_DIR"
