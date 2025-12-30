#!/bin/bash
# run.sh — запуск релизной версии GUI-приложения

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$SCRIPT_DIR/.."

cd "$PROJECT_ROOT"

BINARY="build/auth-app-release"

if [ ! -f "$BINARY" ]; then
    echo "❌ Бинарник не найден. Выполните сначала: ./scripts/build.sh"
    exit 1
fi

echo "🖥️  Запуск GUI-приложения..."
"$BINARY"
