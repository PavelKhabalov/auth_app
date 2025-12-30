#!/bin/bash
# build.sh — сборка debug и release версий

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$SCRIPT_DIR/.."

cd "$PROJECT_ROOT"

echo "🔨 Сборка отладочной версии..."
cargo build

echo "🚀 Сборка релизной версии..."
cargo build --release

mkdir -p build
cp target/debug/auth-app build/auth-app-debug
cp target/release/auth-app build/auth-app-release

echo "✅ Сборка завершена. Бинарники в ./build/"
