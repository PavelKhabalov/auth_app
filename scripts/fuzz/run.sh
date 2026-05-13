#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

TOOL="${1:-all}"
DURATION="${2:-30}"

run_cleanup() {
  "$SCRIPT_DIR/cleanup.sh"
}

run_tool() {
  local tool="$1"
  case "$tool" in
    cargo-fuzz)
      "$SCRIPT_DIR/run_cargo_fuzz.sh" "$DURATION"
      ;;
    afl)
      "$SCRIPT_DIR/run_afl.sh" "$DURATION"
      ;;
    honggfuzz)
      "$SCRIPT_DIR/run_honggfuzz.sh" "$DURATION"
      ;;
    *)
      echo "Unknown tool: $tool"
      echo "Usage: $0 [all|cargo-fuzz|afl|honggfuzz] [duration_seconds]"
      exit 1
      ;;
  esac
}

run_cleanup

if [[ "$TOOL" == "all" ]]; then
  run_tool cargo-fuzz
  run_tool afl
  run_tool honggfuzz
else
  run_tool "$TOOL"
fi
