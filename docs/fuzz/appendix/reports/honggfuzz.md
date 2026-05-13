# Отчет: honggfuzz-rs

## Что запускали

- Инструмент: `honggfuzz-rs` (`cargo hfuzz`)
- Скрипт: `./scripts/fuzz/run.sh honggfuzz 30`
- Длительность по параметру: `30` секунд (`--run_time 30`)
- Источник запуска и параметров: `scripts/fuzz/run_honggfuzz.sh`
- Лог: `docs/fuzz/appendix/logs/honggfuzz.log`

## Что получили (факты из summary)

- Итоговая строка summary:
  - `iterations: 285743`
  - `time: 31`
  - `speed: 9217`
  - `crashes_count: 0`
  - `timeout_count: 0`
  - `new_units_added: 256`
  - `slowest_unit_ms: 23`
  - `branch_coverage_percent: 20`
  - `peak_rss_mb: 71`
- В `workspace` отсутствуют crash-файлы.
- В каталоге `input` после прогона присутствуют 69 `.honggfuzz.cov` файлов (фактический набор входов/юнитов).

## Интерпретация результата

- За выделенное время достигнута высокая скорость исполнения и рост входного набора (`new_units_added: 256`).
- Crash и timeout не обнаружены, что соответствует стабильному поведению на выбранной поверхности.
- Значение `branch_coverage_percent: 20` подтверждает, что пространство ветвлений покрыто частично; есть потенциал расширить семплы и длительность запуска.

## Артефакты и воспроизведение

- Workspace: `docs/fuzz/appendix/crashes/honggfuzz/workspace/`
- Входы: `docs/fuzz/appendix/crashes/honggfuzz/workspace/auth-app-honggfuzz/input/`
- Crash-артефакты: не зафиксированы
- Replay-команда (если crash появится в следующих запусках):

```bash
./scripts/fuzz/replay_honggfuzz.sh docs/fuzz/appendix/crashes/honggfuzz/workspace/<crash_file>
```

## Ссылки на источники

- `docs/fuzz/appendix/logs/honggfuzz.log`
- `docs/fuzz/appendix/crashes/honggfuzz/workspace/auth-app-honggfuzz/input/`
