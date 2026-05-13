# Fuzzing для `auth_app`

Этот раздел - входная точка для проверяющего по практике фаззинга: что запускалось, какие результаты получены и где лежат подтверждающие артефакты.

## Executive summary

- Проверены 3 движка: `cargo-fuzz`, `afl.rs`, `honggfuzz-rs` через единый скрипт `scripts/fuzz/run.sh`.
- Во всех запусках crash не зафиксированы.
- Выявлены производительные сигналы:
  - `cargo-fuzz`: `slow-unit` артефакт
  - `afl.rs`: `1 timeout/hang`
  - `honggfuzz-rs`: `0 timeout`, `0 crash`
- Детальные метрики и ссылки на доказательства собраны в `results.md`, per-tool отчетах и `artifacts.md`.

## Быстрый запуск

1. Подготовить окружение по `setup.md`.
2. Запустить один инструмент:
   - `./scripts/fuzz/run.sh cargo-fuzz 30`
   - `./scripts/fuzz/run.sh afl 30`
   - `./scripts/fuzz/run.sh honggfuzz 30`
3. Запустить все подряд:
   - `./scripts/fuzz/run.sh all 30`

## Навигация по документации

- `setup.md` - установка и подготовка окружения.
- `methodology.md` - цель, модель входов, oracle/инварианты, ограничения.
- `results.md` - сводный анализ трех запусков, интерпретация и задачи разработчикам.
- `artifacts.md` - фактический реестр артефактов (`crash/timeout/slow-unit`) и replay-команды.

## Appendix (доказательная база)

- Логи:
  - `appendix/logs/cargo-fuzz.log`
  - `appendix/logs/afl.log`
  - `appendix/logs/honggfuzz.log`
- Per-tool отчеты:
  - `appendix/reports/cargo-fuzz.md`
  - `appendix/reports/afl.md`
  - `appendix/reports/honggfuzz.md`
- Рабочие директории и артефакты:
  - `appendix/crashes/cargo-fuzz/`
  - `appendix/crashes/afl/`
  - `appendix/crashes/honggfuzz/`
