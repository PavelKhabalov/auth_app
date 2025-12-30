#!/bin/bash
# config.sh — безопасная настройка без sudo и без apt

set -e

echo "🔧 Установка Rust (в домашний каталог)..."
if ! command -v rustc &> /dev/null; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    export PATH="$HOME/.cargo/bin:$PATH"
else
    echo "✅ Rust уже установлен."
fi

echo "ℹ️  Проверка наличия X11 (требуется для GUI)..."
if [ -f /usr/lib/x86_64-linux-gnu/libX11.so.6 ]; then
    echo "✅ libX11 найден."
else
    echo "⚠️  libX11 не найден. GUI может не запуститься."
fi

if [ -f /usr/lib/x86_64-linux-gnu/libGL.so.1 ]; then
    echo "✅ OpenGL (libGL) найден."
else
    echo "⚠️  libGL не найден. Возможны проблемы с рендерингом."
fi

echo "✅ Готово. Можно собирать проект:"
echo "   ./scripts/build.sh"
